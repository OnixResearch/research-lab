//! Pure-Rust Egglog-Style E-Graph Equality Saturation & Cost-Extraction Engine.
//!
//! Zero external crates, `#![forbid(unsafe_code)]`, deterministic `BTreeMap`/`BTreeSet`
//! internals: union-find e-classes, hash-consed e-nodes, full congruence-closure `rebuild`,
//! Datalog-guarded rewrite saturation, bottom-up fixed-point minimal-cost AST extraction,
//! and standard `.egg` source export.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(pub usize);

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "e{}", self.0)
    }
}

#[derive(Debug, Clone, Default)]
pub struct UnionFind {
    parents: Vec<usize>,
}

impl UnionFind {
    pub fn make_set(&mut self) -> Id {
        let id = self.parents.len();
        self.parents.push(id);
        Id(id)
    }

    pub fn find(&self, mut id: Id) -> Id {
        while self.parents[id.0] != id.0 {
            id = Id(self.parents[id.0]);
        }
        id
    }

    pub fn find_mut(&mut self, id: Id) -> Id {
        let root = self.find(id);
        let mut cur = id;
        while self.parents[cur.0] != root.0 {
            let next = Id(self.parents[cur.0]);
            self.parents[cur.0] = root.0;
            cur = next;
        }
        root
    }

    /// Deterministically union two e-classes (smaller root ID wins for canonical stability).
    pub fn union(&mut self, a: Id, b: Id) -> Id {
        let ra = self.find_mut(a);
        let rb = self.find_mut(b);
        if ra == rb {
            return ra;
        }
        let (winner, loser) = if ra.0 < rb.0 { (ra, rb) } else { (rb, ra) };
        self.parents[loser.0] = winner.0;
        winner
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ENode {
    pub op: String,
    pub args: Vec<Id>,
}

impl ENode {
    pub fn leaf(op: &str) -> Self {
        Self {
            op: op.to_string(),
            args: Vec::new(),
        }
    }

    pub fn app(op: &str, args: Vec<Id>) -> Self {
        Self {
            op: op.to_string(),
            args,
        }
    }

    fn canonicalize(&self, uf: &UnionFind) -> Self {
        Self {
            op: self.op.clone(),
            args: self.args.iter().map(|&c| uf.find(c)).collect(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct EClass {
    pub id: Id,
    pub nodes: BTreeSet<ENode>,
    pub parents: Vec<(ENode, Id)>,
    pub tags: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum RecExpr {
    Atom(String),
    App(String, Vec<RecExpr>),
}

impl RecExpr {
    pub fn atom(s: &str) -> Self {
        RecExpr::Atom(s.to_string())
    }

    pub fn app(op: &str, args: Vec<RecExpr>) -> Self {
        RecExpr::App(op.to_string(), args)
    }

    pub fn to_sexpr(&self) -> String {
        match self {
            RecExpr::Atom(s) => s.clone(),
            RecExpr::App(op, args) if args.is_empty() => op.clone(),
            RecExpr::App(op, args) => {
                let parts: Vec<String> = args.iter().map(RecExpr::to_sexpr).collect();
                format!("({op} {})", parts.join(" "))
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pat {
    Var(String),
    App(String, Vec<Pat>),
}

impl Pat {
    pub fn var(name: &str) -> Self {
        Pat::Var(name.to_string())
    }

    pub fn leaf(op: &str) -> Self {
        Pat::App(op.to_string(), Vec::new())
    }

    pub fn app(op: &str, args: Vec<Pat>) -> Self {
        Pat::App(op.to_string(), args)
    }

    pub fn to_egg_sexpr(&self) -> String {
        match self {
            Pat::Var(v) => format!("?{v}"),
            Pat::App(op, args) if args.is_empty() => format!("({op})"),
            Pat::App(op, args) => {
                let parts: Vec<String> = args.iter().map(Pat::to_egg_sexpr).collect();
                format!("({op} {})", parts.join(" "))
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct RewriteRule {
    pub name: String,
    pub lhs: Pat,
    pub rhs: Pat,
    /// Optional Datalog bridge fact tokens that MUST hold for this Egglog rewrite to fire.
    pub required_facts: Vec<String>,
    pub rationale: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaturationStats {
    pub iterations: usize,
    pub saturated_cleanly: bool,
    pub rules_fired: usize,
    pub unions_performed: usize,
    pub eclasses: usize,
    pub enodes: usize,
}

#[derive(Debug, Clone, Default)]
pub struct EGraph {
    uf: UnionFind,
    hashcons: BTreeMap<ENode, Id>,
    classes: BTreeMap<Id, EClass>,
    worklist: Vec<Id>,
}

impl EGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn find(&self, id: Id) -> Id {
        self.uf.find(id)
    }

    pub fn are_equivalent(&self, a: Id, b: Id) -> bool {
        self.uf.find(a) == self.uf.find(b)
    }

    pub fn class_count(&self) -> usize {
        self.classes.len()
    }

    pub fn node_count(&self) -> usize {
        self.classes.values().map(|c| c.nodes.len()).sum()
    }

    pub fn class_nodes(&self, id: Id) -> Option<&BTreeSet<ENode>> {
        let root = self.uf.find(id);
        self.classes.get(&root).map(|c| &c.nodes)
    }

    pub fn class_tags(&self, id: Id) -> Option<&BTreeSet<String>> {
        let root = self.uf.find(id);
        self.classes.get(&root).map(|c| &c.tags)
    }

    pub fn classes(&self) -> &BTreeMap<Id, EClass> {
        &self.classes
    }

    /// Read-only hash-cons lookup for a `RecExpr`, returning its canonical e-class `Id` if present.
    pub fn lookup_expr(&self, expr: &RecExpr) -> Option<Id> {
        match expr {
            RecExpr::Atom(s) => {
                let canon = ENode::leaf(s);
                self.hashcons.get(&canon).map(|&id| self.uf.find(id))
            }
            RecExpr::App(op, args) => {
                let mut child_ids = Vec::with_capacity(args.len());
                for a in args {
                    child_ids.push(self.lookup_expr(a)?);
                }
                let canon = ENode::app(op, child_ids).canonicalize(&self.uf);
                self.hashcons.get(&canon).map(|&id| self.uf.find(id))
            }
        }
    }

    pub fn add(&mut self, node: ENode) -> Id {
        let canon = node.canonicalize(&self.uf);
        if let Some(&existing) = self.hashcons.get(&canon) {
            return self.uf.find(existing);
        }
        let id = self.uf.make_set();
        for &child in &canon.args {
            if let Some(child_class) = self.classes.get_mut(&child) {
                child_class.parents.push((canon.clone(), id));
            }
        }
        let mut nodes = BTreeSet::new();
        nodes.insert(canon.clone());
        self.classes.insert(
            id,
            EClass {
                id,
                nodes,
                parents: Vec::new(),
                tags: BTreeSet::new(),
            },
        );
        self.hashcons.insert(canon, id);
        id
    }

    pub fn add_expr(&mut self, expr: &RecExpr) -> Id {
        match expr {
            RecExpr::Atom(s) => self.add(ENode::leaf(s)),
            RecExpr::App(op, args) => {
                let ids: Vec<Id> = args.iter().map(|a| self.add_expr(a)).collect();
                self.add(ENode::app(op, ids))
            }
        }
    }

    pub fn tag_class(&mut self, id: Id, tag: &str) {
        let root = self.uf.find_mut(id);
        if let Some(cls) = self.classes.get_mut(&root) {
            cls.tags.insert(tag.to_string());
        }
    }

    /// Merge two e-classes and record on worklist for congruence closure.
    pub fn union(&mut self, a: Id, b: Id) -> bool {
        let ra = self.uf.find_mut(a);
        let rb = self.uf.find_mut(b);
        if ra == rb {
            return false;
        }
        let winner = self.uf.union(ra, rb);
        let loser = if winner == ra { rb } else { ra };

        if let Some(loser_class) = self.classes.remove(&loser) {
            if let Some(win_class) = self.classes.get_mut(&winner) {
                win_class.nodes.extend(loser_class.nodes);
                win_class.parents.extend(loser_class.parents);
                win_class.tags.extend(loser_class.tags);
            }
        }
        self.worklist.push(winner);
        true
    }

    /// Restore hash-cons and congruence invariants until worklist reaches fixpoint.
    pub fn rebuild(&mut self) {
        while !self.worklist.is_empty() {
            let mut todo: BTreeSet<Id> = BTreeSet::new();
            while let Some(id) = self.worklist.pop() {
                todo.insert(self.uf.find_mut(id));
            }
            for id in todo {
                self.repair(id);
            }
        }
    }

    fn repair(&mut self, id: Id) {
        let root = self.uf.find_mut(id);
        let parents = match self.classes.get_mut(&root) {
            Some(cls) => std::mem::take(&mut cls.parents),
            None => return,
        };

        let mut new_parents: BTreeMap<ENode, Id> = BTreeMap::new();
        for (p_node, p_class) in parents {
            self.hashcons.remove(&p_node);
            let canon_p = p_node.canonicalize(&self.uf);
            let canon_cls = self.uf.find_mut(p_class);

            if let Some(&other_cls) = self.hashcons.get(&canon_p) {
                let other_root = self.uf.find_mut(other_cls);
                if other_root != canon_cls {
                    self.union(other_root, canon_cls);
                }
            }
            let merged_cls = self.uf.find_mut(canon_cls);
            self.hashcons.insert(canon_p.clone(), merged_cls);

            if let Some(&prev_cls) = new_parents.get(&canon_p) {
                if self.uf.find(prev_cls) != merged_cls {
                    self.union(prev_cls, merged_cls);
                }
            }
            let final_cls = self.uf.find_mut(merged_cls);
            new_parents.insert(canon_p, final_cls);
        }

        // Canonicalize nodes inside the repaired e-class as well.
        let final_root = self.uf.find_mut(root);
        if let Some(cls) = self.classes.get_mut(&final_root) {
            let old_nodes = std::mem::take(&mut cls.nodes);
            for n in old_nodes {
                let cn = n.canonicalize(&self.uf);
                self.hashcons.insert(cn.clone(), final_root);
                cls.nodes.insert(cn);
            }
            cls.parents = new_parents.into_iter().collect();
        }
    }

    fn ematch(&self, pat: &Pat) -> Vec<(Id, BTreeMap<String, Id>)> {
        let mut results = Vec::new();
        for &cid in self.classes.keys() {
            let mut substs = vec![BTreeMap::new()];
            self.match_in_class(pat, cid, &mut substs);
            for s in substs {
                results.push((cid, s));
            }
        }
        results
    }

    fn match_in_class(&self, pat: &Pat, cid: Id, substs: &mut Vec<BTreeMap<String, Id>>) {
        let root = self.uf.find(cid);
        match pat {
            Pat::Var(v) => {
                let mut next = Vec::new();
                for mut s in substs.drain(..) {
                    if let Some(&existing) = s.get(v) {
                        if self.uf.find(existing) == root {
                            next.push(s);
                        }
                    } else {
                        s.insert(v.clone(), root);
                        next.push(s);
                    }
                }
                *substs = next;
            }
            Pat::App(op, arg_pats) => {
                let Some(cls) = self.classes.get(&root) else {
                    substs.clear();
                    return;
                };
                let mut out = Vec::new();
                for node in &cls.nodes {
                    if node.op != *op || node.args.len() != arg_pats.len() {
                        continue;
                    }
                    let mut branch = substs.clone();
                    for (sub_pat, &arg_id) in arg_pats.iter().zip(node.args.iter()) {
                        self.match_in_class(sub_pat, arg_id, &mut branch);
                        if branch.is_empty() {
                            break;
                        }
                    }
                    out.extend(branch);
                }
                *substs = out;
            }
        }
    }

    fn instantiate(&mut self, pat: &Pat, subst: &BTreeMap<String, Id>) -> Option<Id> {
        match pat {
            Pat::Var(v) => subst.get(v).map(|&id| self.uf.find(id)),
            Pat::App(op, args) => {
                let mut child_ids = Vec::with_capacity(args.len());
                for a in args {
                    child_ids.push(self.instantiate(a, subst)?);
                }
                Some(self.add(ENode::app(op, child_ids)))
            }
        }
    }

    /// Run bounded Egglog-style equality saturation with optional Datalog bridge fact guards.
    pub fn saturate(
        &mut self,
        rules: &[RewriteRule],
        active_facts: &BTreeSet<String>,
        max_iters: usize,
        max_nodes: usize,
    ) -> SaturationStats {
        let mut iterations = 0usize;
        let mut rules_fired = 0usize;
        let mut unions_performed = 0usize;
        let mut saturated_cleanly = false;

        for _ in 0..max_iters {
            iterations += 1;
            let mut planned: Vec<(Id, Pat, BTreeMap<String, Id>, String)> = Vec::new();

            for rule in rules {
                if !rule
                    .required_facts
                    .iter()
                    .all(|req| active_facts.contains(req))
                {
                    continue;
                }
                for (matched_id, subst) in self.ematch(&rule.lhs) {
                    planned.push((matched_id, rule.rhs.clone(), subst, rule.name.clone()));
                }
            }

            let mut changed_this_iter = false;
            let mut applied_rules_this_iter = BTreeSet::new();

            for (lhs_id, rhs_pat, subst, rule_name) in planned {
                if self.node_count() >= max_nodes {
                    break;
                }
                let before_nodes = self.node_count();
                if let Some(rhs_id) = self.instantiate(&rhs_pat, &subst) {
                    if self.node_count() > before_nodes {
                        changed_this_iter = true;
                    }
                    if self.union(lhs_id, rhs_id) {
                        unions_performed += 1;
                        changed_this_iter = true;
                        applied_rules_this_iter.insert(rule_name);
                    }
                }
            }

            rules_fired += applied_rules_this_iter.len();
            self.rebuild();

            if !changed_this_iter {
                saturated_cleanly = true;
                break;
            }
            if self.node_count() >= max_nodes {
                break;
            }
        }

        SaturationStats {
            iterations,
            saturated_cleanly,
            rules_fired,
            unions_performed,
            eclasses: self.class_count(),
            enodes: self.node_count(),
        }
    }

    /// Extract the minimal-cost canonical `RecExpr` for every e-class via bottom-up fixpoint DP.
    pub fn extract_best(&self, cost_model: &CostModel, root: Id) -> Option<(u64, RecExpr)> {
        let mut best: BTreeMap<Id, (u64, ENode)> = BTreeMap::new();

        loop {
            let mut changed = false;
            for (&cid, cls) in &self.classes {
                for node in &cls.nodes {
                    let mut total = cost_model.op_cost(&node.op);
                    let mut all_ready = true;
                    for &child in &node.args {
                        let croot = self.uf.find(child);
                        if let Some(&(child_cost, _)) = best.get(&croot) {
                            total = total.saturating_add(child_cost);
                        } else {
                            all_ready = false;
                            break;
                        }
                    }
                    if !all_ready {
                        continue;
                    }
                    let replace = match best.get(&cid) {
                        None => true,
                        Some((cur_cost, cur_node)) => {
                            total < *cur_cost || (total == *cur_cost && node < cur_node)
                        }
                    };
                    if replace {
                        best.insert(cid, (total, node.clone()));
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }

        let target = self.uf.find(root);
        let (cost, _) = best.get(&target)?;
        let expr = self.reconstruct(target, &best, 0)?;
        Some((*cost, expr))
    }

    fn reconstruct(
        &self,
        cid: Id,
        best: &BTreeMap<Id, (u64, ENode)>,
        depth: usize,
    ) -> Option<RecExpr> {
        if depth > 64 {
            return None;
        }
        let root = self.uf.find(cid);
        let (_, node) = best.get(&root)?;
        if node.args.is_empty() {
            Some(RecExpr::Atom(node.op.clone()))
        } else {
            let mut args = Vec::with_capacity(node.args.len());
            for &child in &node.args {
                args.push(self.reconstruct(child, best, depth + 1)?);
            }
            Some(RecExpr::App(node.op.clone(), args))
        }
    }
}

/// Transparent, deterministic integer cost model for Onix RSI architecture extraction.
///
/// Lower cost is better:
/// - Unfused generic combinators (`compose`, `guard`, `verify`) carry orchestration overhead.
/// - Fused, verified, retraction-safe hybrid operators carry lower cost because they eliminate
///   duplicate runtime passes, unsafe in-place overwrites, or unverified self-modification paths.
#[derive(Debug, Clone)]
pub struct CostModel {
    op_costs: BTreeMap<String, u64>,
    default_cost: u64,
}

impl Default for CostModel {
    fn default() -> Self {
        let mut m = BTreeMap::new();
        // Raw primitives & tokens
        for (op, cost) in [
            // Leaf parameters
            ("rwkv7", 10),
            ("inkling2", 12),
            ("sexpr", 28), // higher stack-depth risk on fixed-state 1.5B RNN
            ("rust_dsl", 8),
            ("dev_traces", 8),
            ("lora", 14),
            ("delta_s", 10),
            ("bt_guard", 8),
            ("zero_init", 9),
            ("noble", 9),
            ("aeneas", 9),
            ("falsifier_swarm", 10),
            ("mneme_lineage", 7),
            ("data_lab_sha256", 7),
            ("campaign_core", 8),
            ("systems_rlm", 9),
            ("fabric_delta_s", 10),
            ("bounded_exec", 8),
            ("vein", 8),
            ("valence", 7),
            ("kamacite_basalt", 9),
            // Wave Y5+Y1, Z1-Z3, X3-d/X3-e empirical law leaf tokens (Vault Notes 26-28)
            ("rwkv7_24l", 12),
            ("layers_2l", 8),
            ("sparse_expert", 10),
            ("rwkv7_26l_plus_6p94pct", 9),
            ("birth_drift_zero", 4),
            ("routed_sparse_expert", 10),
            ("nullspace_lm_head", 9),
            ("post_hoc_latent_bridge", 46), // empirically failed p_1 >= 0.119 across 9 Z1-Z3 mechanisms
            ("compact_discrete_program_or_text", 9), // empirically 19/48, 96 B/task on frozen RWKV-7
            ("asymmetric_rust_sexpr", 34), // 12/32 recall loss on hard 4-tier Lisp conditionals (X3-e)
            ("symmetric_dual_dsl", 12),
            ("python_subset_dsl", 8),
            ("sleep_prefix_state_ungated", 36), // 1/12 retention bleed on held-out probes (Y5 Arm 3)
            // Sprint 2 empirical law leaf tokens (Vault Notes 29-35: Waves Z4-Z6, Y6-v2/v3, X3-f/X4/X5)
            ("token_wise_modular_shared_head", 42), // Y6/Y6-v2 mid-sequence gate drift + 7.95x norm skew
            ("prompt_locked_routed_head", 9), // Y6-v3: 115x lower co-firing, 19/36 unified win, 0 ret loss
            ("qwen3_8b_check_escalation", 10),
            ("k4_soft_thought_telepathy", 8), // Z4/Z5: F=128 filler survival & 36/36 RSI synthesis
            ("multihop_filler_invariant", 8), // Z6: +81.25 pp over live English text, 1.96x faster compose
            ("same_model_dual_dsl", 38), // X5 blind lockbox falsification: 4/8 correlated false consensus
            ("cross_model_dual_dsl", 10),
            ("model_a_rust_dsl", 8),
            ("model_b_py_dsl", 8),
            // Sprint 3-5 empirical law leaf tokens (Vault Notes 36-42: Waves Z7/Z8/Z9, X6/X7, Y7/Y8, E1-E4)
            ("unprojected_linear_latent_ridge", 44), // Wave Z7: 10/32 odd-parity OOD drop (FP16 == INT8)
            ("alpha_res_zero_u_slot_256b", 7), // Wave Z8: 10/32 -> 29/32 OOD, beats 16/32-tok 2-shot text & 14.7x faster compose
            ("fewshot_budgeted_text_32tok", 24), // Wave Z8 Track B: 3/48 joint VM vs 16/48 latent, 14.7x slower compose
            ("bespoke_ood_spec_ir", 48),         // Wave X7 falsification: 121/128 compile faults
            ("flat_zero_indent_prose", 40), // Wave X7 isolation: 6/8 false consensus on stripped indent
            ("indent_preserved_native_ast", 8), // Wave X7: 8/8 indented vs 2/8 flat
            ("egglog_formal_egraph_prover", 8), // Wave E1/E4: FIRST blind zero-check ADVANCE_BLIND_LOCKBOX (24/24 & 27/32 proofs, 0 false cons)
            ("full_paren_sleep_printer", 38),   // Wave E2: 3.6x NLL inflation (0.3933)
            ("precedence_natural_printer", 7),  // Wave E3: -77.0% parens, 4.51x NLL drop (0.0871)
            ("egglog_m3_equiv_forms", 8), // Wave E3: +38.9 pp (34/36 vs 20/36 base & 1-form, p=6.10e-5, 12/12 ret)
            ("gen6_egglog_subroutines", 8), // Wave E2/E3: 3 nested Gen-6 subroutines (-47.3% to -48.5% bytecode, 100% preserved)
            // Sprint 6 empirical law leaf tokens (Vault Notes 43-44: Waves E4b, R1, Z10)
            ("unconstrained_896tok_thinking", 46), // Wave E4: 62/64 empty-code truncations (2/32, NO_ADVANCE)
            ("two_stage_capped_think_256_448", 7), // Wave E4b: 31/32 (96.9%), 0/40 truncations, 5 syntactic-diff proofs, 7/8 E-class repairs
            ("stacked_gen2_1form_sleep", 42), // Wave R1 ablation: -25.0 pp catastrophic forgetting (48/48 -> 36/48)
            ("stacked_gen2_egglog_m3_shield", 7), // Wave R1: +25.0 pp overfitting immunity (48/48, p=2.44e-4, 0.0 birth drift, 12/12 ret)
            ("dev_val_selected_alpha_res", 38), // Wave Z10 catch: in-dist DEV-val re-selects alpha_res=1.0 hurting OOD parity
            ("hard_pinned_alpha_res_zero_26l", 7), // Wave Z10: 18/32 ADVANCE_BLIND_LOCKBOX, +4/-0 VM sleep compounding, 0.0 birth drift
            // Sprint 7-9 + noble-lang @ 8ade7e1f empirical law leaf tokens (Vault Notes 45-50)
            ("kv_cache_linear_transformer_swarm", 48), // Wave S2 control: Qwen3-8B 613 MB/agent @ 2K ctx, 1.83x slow down
            ("rwkv7_o1_state_6144_cluster", 6), // Wave S2/S3: 6,144 simultaneous live RWKV-7 agents across 3 Sparks, 7,360 tok/s, O(1)
            ("zero_prior_direct_noble_synth", 46), // Wave N1: 0/60 zero-prior Noble direct synth (59/60 static stack rejections)
            ("rust_dsl_to_noble_cert_lowering", 7), // Wave N2: 33/36 (91.7%) certified Noble via Rust-DSL->Noble lowering + noble-eq-trace/v1
            ("unverified_bv64_dag_opt", 42), // Untrusted optimizer without Lean-proved witness replay
            ("egglog3_ngraph_cert3_13_bv64_rules", 6), // noble-lang @ 8ade7e1f: egglog 3.0.0 ngraph-opt + ngraph-cert/3 13 Lean-proved BV64 rules
            ("qwen3_priority_single_round_frontier", 36), // Wave H1: 57/88 suboptimal tie-break vs Inkling 64/88
            ("inkling_priority_diff_repair_n88", 7), // Wave H2: 70/88 (79.55% record, +5/-0 vs Inkling p1=0.031, 9/16 Multi-File Rust SWE)
            ("monotone_pure_prose_stacked_sleep", 7), // Wave Z11 (27/32, +6/-0 VM p=0.0156) + Wave R2 (0->8->15/48 monotone, 48/48 Quad-Hybrid)
            // Base component constructors
            ("loop_block", 18),
            ("skill_vm", 18),
            ("sleep_consolidate", 22),
            ("latent_comm", 20),
            ("spawn_expert", 22),
            ("zero_drift_grow", 24),
            ("frozen_backbone_comms", 18),
            ("zero_check_self_verify", 22),
            ("modular_compose", 24),
            ("hybrid_accelerate", 24),
            ("trained_latent_comms", 22),
            ("egglog_compress", 16),
            ("formal_verify", 15),
            ("zero_chk_verify", 14),
            ("retract_guard", 12),
            ("crypto_split_audit", 12),
            ("bounded_frontier", 14),
            ("saga_offload", 15),
            ("fabric_transfer", 16),
            ("cap_sandbox", 14),
            ("seam_refactor", 14),
            ("evidence_ir", 12),
            ("interchange_bridge", 15),
            // Unfused generic combinators (higher orchestration/overhead cost)
            ("compose", 25),
            ("guard", 18),
            ("verify", 18),
            // Fused high-leverage hybrid compositions (lower net cost!)
            ("fused_sssm_bt", 14),
            ("consolidated_skill_loop", 16),
            ("verified_growing_rwkv7", 15),
            ("retractable_latent_bt", 13),
            ("blind_certified", 12),
            ("quarantined_sleep_lora", 14),
            ("formally_verified_skill_vm", 13),
            ("fabric_retractable_swarm", 15),
            ("sandboxed_rsi_loop", 13),
            ("valence_attested_frontier", 12),
            ("seam_refactored_skill_vm", 14),
            ("typed_steel_bridge", 16),
            ("exact_zero_drift_grown_26l", 12),
            ("zero_regression_sleep_consolidated", 11),
            ("counterexample_repaired_consensus_100pct", 11),
            ("prompt_locked_modular_rwkv7", 10),
            ("super_pareto_hybrid_rwkv7_qwen3", 10),
            ("trained_multihop_latent_telepathy", 10),
            ("cross_model_zero_check_consensus", 10),
            ("tri_pillar_autonomous_rsi_stack", 11),
            // Sprint 3-5 fused high-leverage empirical compositions
            ("noise_projected_latent_256b", 9),
            ("egglog_formally_proved_consensus", 9),
            ("egglog_compressed_gen6_vm", 10),
            ("precedence_egglog_m3_sleep", 9),
            ("arch16_quad_pillar_verified_stack", 10),
            // Sprint 6 fused high-leverage empirical compositions
            ("capped_think_syntactic_egglog_prover", 8),
            ("stacked_egglog_m3_immune_sleep", 8),
            ("hard_pinned_sleep_latent_26l_stack", 8),
            // Sprint 7-9 + noble-lang @ 8ade7e1f fused high-leverage empirical compositions
            ("cluster_6144_o1_rwkv7_swarm", 7),
            ("certified_rust_to_noble_lowered_vm", 7),
            ("noble_egglog3_ngraph_cert3_dag_opt", 7),
            ("hard_frontier_inkling_diff_repair_stack", 7),
            ("z11_r2_monotone_hardpin_rsi_stack", 7),
        ] {
            m.insert(op.to_string(), cost);
        }
        Self {
            op_costs: m,
            default_cost: 20,
        }
    }
}

impl CostModel {
    pub fn with_default_cost(default_cost: u64) -> Self {
        Self {
            op_costs: BTreeMap::new(),
            default_cost,
        }
    }

    pub fn set_op_cost(&mut self, op: impl Into<String>, cost: u64) -> &mut Self {
        self.op_costs.insert(op.into(), cost);
        self
    }

    pub fn op_cost(&self, op: &str) -> u64 {
        self.op_costs.get(op).copied().unwrap_or(self.default_cost)
    }

    pub fn expr_cost(&self, expr: &RecExpr) -> u64 {
        match expr {
            RecExpr::Atom(s) => self.op_cost(s),
            RecExpr::App(op, args) => args
                .iter()
                .map(|a| self.expr_cost(a))
                .fold(self.op_cost(op), u64::saturating_add),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedHybrid {
    pub candidate_id: String,
    pub label: String,
    pub initial_sexpr: String,
    pub extracted_sexpr: String,
    pub initial_cost: u64,
    pub extracted_cost: u64,
    pub cost_saving: u64,
    pub eclass_id: usize,
    pub supporting_facts: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ArchitectureSaturationOutput {
    pub stats: SaturationStats,
    pub extracted_hybrids: Vec<ExtractedHybrid>,
    pub egglog_source: String,
}

/// Build the canonical Onix RSI + companion-lab Egglog rewrite ruleset.
pub fn build_onix_rewrite_rules() -> Vec<RewriteRule> {
    let v = Pat::var;
    let l = Pat::leaf;
    let a = Pat::app;

    vec![
        // Algebraic laws (always enabled)
        RewriteRule {
            name: "compose-comm".to_string(),
            lhs: a("compose", vec![v("x"), v("y")]),
            rhs: a("compose", vec![v("y"), v("x")]),
            required_facts: vec![],
            rationale: "Commutative composition allows symmetric fusion across labs".to_string(),
        },
        RewriteRule {
            name: "compose-idem".to_string(),
            lhs: a("compose", vec![v("x"), v("x")]),
            rhs: v("x"),
            required_facts: vec![],
            rationale: "Eliminate redundant self-composition".to_string(),
        },
        RewriteRule {
            name: "guard-idem".to_string(),
            lhs: a("guard", vec![a("guard", vec![v("x"), v("g")]), v("g")]),
            rhs: a("guard", vec![v("x"), v("g")]),
            required_facts: vec![],
            rationale: "Collapse duplicate identical safety guards".to_string(),
        },
        // Architectural fusion rules (bridged from Datalog facts)
        RewriteRule {
            name: "fuse-rwkv7-sssm-bt".to_string(),
            lhs: a(
                "compose",
                vec![
                    a("loop_block", vec![l("rwkv7")]),
                    a("latent_comm", vec![l("delta_s"), l("bt_guard")]),
                ],
            ),
            rhs: a("fused_sssm_bt", vec![l("rwkv7"), l("delta_s")]),
            required_facts: vec!["cap:loop_horizon".to_string()],
            rationale: "Fuse O(R*T) looped RWKV-7 block with BT-guarded latent Delta-S communication".to_string(),
        },
        RewriteRule {
            name: "fuse-retractable-latent-bt".to_string(),
            lhs: a(
                "guard",
                vec![
                    a("latent_comm", vec![l("delta_s"), l("bt_guard")]),
                    a("retract_guard", vec![l("mneme_lineage")]),
                ],
            ),
            rhs: a(
                "retractable_latent_bt",
                vec![l("delta_s"), l("mneme_lineage")],
            ),
            required_facts: vec!["cap:retractable_state".to_string()],
            rationale: "Eliminate in-place fast-weight retraction leaks via Mneme lineage rollback guard".to_string(),
        },
        RewriteRule {
            name: "fuse-skill-vm-sleep-consolidation".to_string(),
            lhs: a(
                "compose",
                vec![
                    a("skill_vm", vec![v("lang")]),
                    a("sleep_consolidate", vec![l("dev_traces"), l("lora")]),
                ],
            ),
            rhs: a("consolidated_skill_loop", vec![v("lang"), l("lora")]),
            required_facts: vec!["cap:sleep_consolidation".to_string()],
            rationale: "Consolidate verified DEV skill-VM traces into gated LoRA sleep weights".to_string(),
        },
        RewriteRule {
            name: "quarantine-sleep-consolidation".to_string(),
            lhs: a(
                "guard",
                vec![
                    a("sleep_consolidate", vec![l("dev_traces"), l("lora")]),
                    a("crypto_split_audit", vec![l("data_lab_sha256")]),
                ],
            ),
            rhs: a(
                "quarantined_sleep_lora",
                vec![l("dev_traces"), l("data_lab_sha256")],
            ),
            required_facts: vec!["cap:split_quarantine".to_string()],
            rationale: "Cryptographically quarantine DEV sleep traces against VAL/lockbox leakage via data-lab SHA-256".to_string(),
        },
        RewriteRule {
            name: "fuse-verified-growing-rwkv7".to_string(),
            lhs: a(
                "verify",
                vec![
                    a(
                        "compose",
                        vec![
                            a("spawn_expert", vec![l("rwkv7"), l("zero_init")]),
                            a("loop_block", vec![l("rwkv7")]),
                        ],
                    ),
                    a("formal_verify", vec![l("noble")]),
                ],
            ),
            rhs: a("verified_growing_rwkv7", vec![l("noble"), l("zero_init")]),
            required_facts: vec!["cap:formal_verification".to_string()],
            rationale: "Pair zero-init RWKV-7 expert spawning with formal invariance verification".to_string(),
        },
        RewriteRule {
            name: "fuse-formal-skill-vm".to_string(),
            lhs: a(
                "verify",
                vec![
                    a("skill_vm", vec![l("rust_dsl")]),
                    a("formal_verify", vec![l("aeneas")]),
                ],
            ),
            rhs: a(
                "formally_verified_skill_vm",
                vec![l("rust_dsl"), l("aeneas")],
            ),
            required_facts: vec!["cap:formal_verification".to_string()],
            rationale: "Formally verify synthesized Rust-DSL bytecode skills via Aeneas/zero-check-point verification".to_string(),
        },
        RewriteRule {
            name: "fuse-blind-certified".to_string(),
            lhs: a(
                "verify",
                vec![v("x"), a("zero_chk_verify", vec![l("falsifier_swarm")])],
            ),
            rhs: a("blind_certified", vec![v("x"), l("falsifier_swarm")]),
            required_facts: vec!["cap:blind_lockbox".to_string()],
            rationale: "Certify synthesized architectures via blind single-use lockbox + adversarial falsifier swarm".to_string(),
        },
        RewriteRule {
            name: "fuse-fabric-latent-swarm".to_string(),
            lhs: a(
                "compose",
                vec![
                    a(
                        "retractable_latent_bt",
                        vec![l("delta_s"), l("mneme_lineage")],
                    ),
                    a("fabric_transfer", vec![l("fabric_delta_s")]),
                ],
            ),
            rhs: a(
                "fabric_retractable_swarm",
                vec![l("delta_s"), l("fabric_delta_s")],
            ),
            required_facts: vec!["cap:state_exchange".to_string()],
            rationale: "Exchange retractable RWKV-7 Delta-S states across heterogeneous Spark workers via fabric-lab".to_string(),
        },
        RewriteRule {
            name: "fuse-sandboxed-rsi-loop".to_string(),
            lhs: a(
                "guard",
                vec![
                    a("fused_sssm_bt", vec![l("rwkv7"), l("delta_s")]),
                    a("cap_sandbox", vec![l("bounded_exec")]),
                ],
            ),
            rhs: a("sandboxed_rsi_loop", vec![l("rwkv7"), l("bounded_exec")]),
            required_facts: vec!["cap:capability_sandbox".to_string()],
            rationale: "Enforce capability sandboxing over self-modifying RSI loops via bounded-exec/cap-root".to_string(),
        },
        RewriteRule {
            name: "fuse-valence-frontier".to_string(),
            lhs: a(
                "verify",
                vec![
                    a("bounded_frontier", vec![l("campaign_core")]),
                    a("evidence_ir", vec![l("valence")]),
                ],
            ),
            rhs: a(
                "valence_attested_frontier",
                vec![l("campaign_core"), l("valence")],
            ),
            required_facts: vec!["cap:evidence_ir".to_string()],
            rationale: "Bind Campaign frontier selections to Valence BLAKE3 Evidence IR receipts with explicit non-claims".to_string(),
        },
        RewriteRule {
            name: "fuse-seam-refactored-vm".to_string(),
            lhs: a(
                "compose",
                vec![
                    a("skill_vm", vec![l("rust_dsl")]),
                    a("seam_refactor", vec![l("vein")]),
                ],
            ),
            rhs: a("seam_refactored_skill_vm", vec![l("rust_dsl"), l("vein")]),
            required_facts: vec!["cap:structural_refactoring".to_string()],
            rationale: "Use Vein structural similarity to discover earned subroutine seams inside crystallized Rust-DSL skills".to_string(),
        },
        RewriteRule {
            name: "fuse-steel-interchange".to_string(),
            lhs: a(
                "guard",
                vec![
                    a("skill_vm", vec![l("sexpr")]),
                    a("interchange_bridge", vec![l("kamacite_basalt")]),
                ],
            ),
            rhs: a("typed_steel_bridge", vec![l("sexpr"), l("kamacite_basalt")]),
            required_facts: vec!["cap:typed_interchange".to_string()],
            rationale: "Enforce lossless Nickel/Rust/Steel DTO boundaries via Kamacite + Basalt UCAN contracts".to_string(),
        },
        // === Verified Empirical Architectural Laws (Vault Notes 26-28: Waves Z1-Z3, Y5+Y1, X3-d/X3-e) ===
        RewriteRule {
            name: "law-zero-drift-grow-rwkv7".to_string(),
            lhs: a(
                "zero_drift_grow",
                vec![l("rwkv7_24l"), l("layers_2l"), l("sparse_expert")],
            ),
            rhs: a(
                "exact_zero_drift_grown_26l",
                vec![l("rwkv7_26l_plus_6p94pct"), l("birth_drift_zero")],
            ),
            required_facts: vec!["cap:zero_drift_growth".to_string()],
            rationale: "Wave Y5+Y1 empirical law (Note 27): growing RWKV-7 24L -> 26L (+2 identity-residual layers + zero-init sparse expert, +6.94% params) preserves exact 0.0 birth drift across 1,048,576 live logits".to_string(),
        },
        RewriteRule {
            name: "law-nullspace-sleep-consolidation".to_string(),
            lhs: a(
                "sleep_consolidate",
                vec![
                    a(
                        "compose",
                        vec![l("routed_sparse_expert"), l("nullspace_lm_head")],
                    ),
                    l("dev_traces"),
                ],
            ),
            rhs: a(
                "zero_regression_sleep_consolidated",
                vec![l("routed_sparse_expert"), l("nullspace_lm_head")],
            ),
            required_facts: vec!["cap:nullspace_sleep_consolidation".to_string()],
            rationale: "Wave Y5+Y1 empirical law (Note 27): DEV-routed sparse expert + retention-nullspace lm_head yields 0/12 base-skill regressions and 36/36 unseen held-out NLL drop (t=-14.36)".to_string(),
        },
        RewriteRule {
            name: "law-frozen-backbone-comms-prefer-discrete".to_string(),
            lhs: a(
                "frozen_backbone_comms",
                vec![l("rwkv7"), l("post_hoc_latent_bridge")],
            ),
            rhs: a(
                "frozen_backbone_comms",
                vec![l("rwkv7"), l("compact_discrete_program_or_text")],
            ),
            required_facts: vec!["cap:discrete_swarm_comms".to_string()],
            rationale: "Wave Z1-Z3 empirical law (Notes 25/26/28): across 9 post-hoc latent-comms mechanisms on frozen RWKV-7 none cleared p_1 < 0.05 over solo controls; prefer compact discrete program/text tokens (96 B, 19/48)".to_string(),
        },
        RewriteRule {
            name: "law-zero-check-upgrade-symmetric-dsl".to_string(),
            lhs: a("zero_check_self_verify", vec![l("asymmetric_rust_sexpr")]),
            rhs: a("zero_check_self_verify", vec![l("symmetric_dual_dsl")]),
            required_facts: vec!["cap:zero_check_self_verify".to_string()],
            rationale: "Wave X3-e empirical law (Note 26): eliminate 12/32 asymmetric Lisp compile-fault recall loss by upgrading to symmetric imperative dual DSLs".to_string(),
        },
        RewriteRule {
            name: "law-zero-check-symmetric-dual-dsl".to_string(),
            lhs: a("zero_check_self_verify", vec![l("symmetric_dual_dsl")]),
            rhs: a(
                "counterexample_repaired_consensus_100pct",
                vec![l("rust_dsl"), l("python_subset_dsl")],
            ),
            required_facts: vec!["cap:zero_check_self_verify".to_string()],
            rationale: "Wave X3-d/X3-e empirical law (Note 26): zero-check symmetric dual-DSL consensus achieves 100% precision (0 false consensus) and 7/7 live counterexample differential repair".to_string(),
        },
        // === Verified Sprint-2 Empirical Architectural Laws (Vault Notes 29-35: Waves Z4-Z6, Y6-v2/v3, X5) ===
        RewriteRule {
            name: "law-prompt-locked-modular-routed-head".to_string(),
            lhs: a(
                "modular_compose",
                vec![l("rwkv7_26l_plus_6p94pct"), l("token_wise_modular_shared_head")],
            ),
            rhs: a(
                "prompt_locked_modular_rwkv7",
                vec![l("rwkv7_26l_plus_6p94pct"), l("prompt_locked_routed_head")],
            ),
            required_facts: vec!["cap:prompt_locked_modular".to_string()],
            rationale: "Wave Y6-v3 empirical law (Note 35): locking expert gates at prefill + native RoutedLmHeadDeltas cuts off-diagonal co-firing 115x (0.213 -> 0.00185), eliminates 7.95x norm skew, preserves 12/12 retention, and wins 19/36 unified".to_string(),
        },
        RewriteRule {
            name: "law-check-gated-super-pareto-hybrid".to_string(),
            lhs: a(
                "hybrid_accelerate",
                vec![
                    a(
                        "prompt_locked_modular_rwkv7",
                        vec![l("rwkv7_26l_plus_6p94pct"), l("prompt_locked_routed_head")],
                    ),
                    l("qwen3_8b_check_escalation"),
                ],
            ),
            rhs: a(
                "super_pareto_hybrid_rwkv7_qwen3",
                vec![l("prompt_locked_routed_head"), l("qwen3_8b_check_escalation")],
            ),
            required_facts: vec![
                "cap:prompt_locked_modular".to_string(),
                "cap:super_pareto_hybrid".to_string(),
            ],
            rationale: "Wave Y6-v2/v3 empirical law (Notes 33 & 35): pure public-check-failure escalation from prompt-locked modular RWKV-7 to Qwen3-8B achieves strict super-Pareto dominance (25/36 vs 24/36, 1.363x speedup, 0 silent false passes)".to_string(),
        },
        RewriteRule {
            name: "law-trained-multihop-latent-telepathy".to_string(),
            lhs: a(
                "trained_latent_comms",
                vec![l("rwkv7"), l("post_hoc_latent_bridge")],
            ),
            rhs: a(
                "trained_multihop_latent_telepathy",
                vec![l("k4_soft_thought_telepathy"), l("multihop_filler_invariant")],
            ),
            required_facts: vec![
                "cap:trained_latent_telepathy".to_string(),
                "cap:multihop_latent_supremacy".to_string(),
            ],
            rationale: "Wave Z4-Z6 empirical law (Notes 31/32/34): Layer-0 gradient-trained K=4 input-injected latent telepathy survives F=128 filler (p=4.48e-44), lifts synthesis 0/36 -> 36/36, and beats live multi-hop English text by +81.25 pp (p=1.49e-8, 1.96x faster compose)".to_string(),
        },
        RewriteRule {
            name: "law-cross-model-zero-check-consensus".to_string(),
            lhs: a("zero_check_self_verify", vec![l("same_model_dual_dsl")]),
            rhs: a(
                "cross_model_zero_check_consensus",
                vec![l("model_a_rust_dsl"), l("model_b_py_dsl")],
            ),
            required_facts: vec!["cap:cross_model_zero_check".to_string()],
            rationale: "Wave X5 blind lockbox falsification law (Note 35): same-model dual-DSL suffered 4/8 correlated spec misinterpretations (NO_ADVANCE); eliminate correlated false consensus via cross-model dual-language verification".to_string(),
        },
        RewriteRule {
            name: "law-tri-pillar-rsi-synthesis-fusion".to_string(),
            lhs: a(
                "verify",
                vec![
                    a(
                        "compose",
                        vec![
                            a(
                                "super_pareto_hybrid_rwkv7_qwen3",
                                vec![l("prompt_locked_routed_head"), l("qwen3_8b_check_escalation")],
                            ),
                            a(
                                "trained_multihop_latent_telepathy",
                                vec![l("k4_soft_thought_telepathy"), l("multihop_filler_invariant")],
                            ),
                        ],
                    ),
                    a(
                        "cross_model_zero_check_consensus",
                        vec![l("model_a_rust_dsl"), l("model_b_py_dsl")],
                    ),
                ],
            ),
            rhs: a(
                "tri_pillar_autonomous_rsi_stack",
                vec![
                    l("prompt_locked_routed_head"),
                    l("k4_soft_thought_telepathy"),
                    l("cross_model_dual_dsl"),
                ],
            ),
            required_facts: vec![
                "cap:prompt_locked_modular".to_string(),
                "cap:super_pareto_hybrid".to_string(),
                "cap:multihop_latent_supremacy".to_string(),
                "cap:cross_model_zero_check".to_string(),
            ],
            rationale: "Cross-pillar Sprint-2 synthesis (Notes 31-35): fuse prompt-locked modular RWKV-7/Qwen3-8B super-Pareto hybrid + multi-hop K=4 latent telepathy + cross-model blind zero-check consensus into one unified RSI stack".to_string(),
        },
        // === Verified Sprint 3-5 Empirical Architectural Laws (Vault Notes 36-42: Waves Z7/Z8/Z9, X6/X7, Y7/Y8, E1-E4) ===
        RewriteRule {
            name: "law-noise-projected-latent-ood-supremacy".to_string(),
            lhs: a(
                "trained_latent_comms",
                vec![l("rwkv7"), l("unprojected_linear_latent_ridge")],
            ),
            rhs: a(
                "noise_projected_latent_256b",
                vec![
                    l("alpha_res_zero_u_slot_256b"),
                    l("multihop_filler_invariant"),
                ],
            ),
            required_facts: vec!["cap:noise_projected_latent_telepathy".to_string()],
            rationale: "Wave Z7->Z8 empirical law (Notes 36 & 38): projecting out orthogonal OOD noise (alpha_res=0.0) + u_slot 256 B INT8 lifts odd-parity OOD 10/32 -> 29/32 (90.6%), falsifies FP16 quantization ceiling, and beats strong 16/32-tok 2-shot text on both accuracy (p=7e-4) and 14.7x compose speed".to_string(),
        },
        RewriteRule {
            name: "law-retract-bespoke-spec-ir".to_string(),
            lhs: a("zero_check_self_verify", vec![l("bespoke_ood_spec_ir")]),
            rhs: a(
                "zero_check_self_verify",
                vec![l("indent_preserved_native_ast")],
            ),
            required_facts: vec!["cap:indent_preserved_specs".to_string()],
            rationale: "Wave X7 empirical law (Note 39): retract bespoke 220-tok SPEC_IR (121/128 compile faults) and stripped zero-indent bullets (6/8 false consensus) in favor of indentation-preserved native Rust-DSL / Python-AST (24/24, 0 false consensus)".to_string(),
        },
        RewriteRule {
            name: "law-egglog-formal-cross-model-proof".to_string(),
            lhs: a(
                "verify",
                vec![
                    a(
                        "cross_model_zero_check_consensus",
                        vec![l("model_a_rust_dsl"), l("model_b_py_dsl")],
                    ),
                    a("formal_verify", vec![l("egglog_formal_egraph_prover")]),
                ],
            ),
            rhs: a(
                "egglog_formally_proved_consensus",
                vec![
                    l("indent_preserved_native_ast"),
                    l("egglog_formal_egraph_prover"),
                ],
            ),
            required_facts: vec!["cap:egglog_formal_equiv".to_string()],
            rationale: "Wave E1/E4 empirical law (Notes 40 & 41): live pure-Rust Egglog dual-AST formal equivalence achieves FIRST blind zero-check ADVANCE_BLIND_LOCKBOX (24/24 proofs, 0 false consensus, 4 bugs beyond fuzz) and replicates 27/32 catching 2 silent Qwen3-8B bugs".to_string(),
        },
        RewriteRule {
            name: "law-egglog-gen6-bytecode-compression".to_string(),
            lhs: a(
                "compose",
                vec![
                    a("skill_vm", vec![l("rust_dsl")]),
                    a("egglog_compress", vec![l("gen6_egglog_subroutines")]),
                ],
            ),
            rhs: a(
                "egglog_compressed_gen6_vm",
                vec![l("rust_dsl"), l("gen6_egglog_subroutines")],
            ),
            required_facts: vec!["cap:egglog_skill_compression".to_string()],
            rationale: "Wave E2/E3 empirical law (Notes 40 & 41): joint DEV Egglog anti-unification discovers 3 nested Gen-6 subroutines cutting bytecode -47.3% to -48.5% at 1.417x VM speedup with 100% hidden test preservation".to_string(),
        },
        RewriteRule {
            name: "law-precedence-egglog-m3-sleep".to_string(),
            lhs: a(
                "sleep_consolidate",
                vec![
                    a(
                        "compose",
                        vec![l("full_paren_sleep_printer"), l("egglog_m3_equiv_forms")],
                    ),
                    l("dev_traces"),
                ],
            ),
            rhs: a(
                "precedence_egglog_m3_sleep",
                vec![l("precedence_natural_printer"), l("egglog_m3_equiv_forms")],
            ),
            required_facts: vec!["cap:egglog_precedence_sleep".to_string()],
            rationale: "Wave E2->E3 empirical law (Notes 40 & 41): replacing fully-parenthesized printer with precedence-aware M=3 Egglog sleep consolidation jumps +38.9 pp (34/36 vs 20/36 base & 1-form, p=6.10e-5, 12/12 retention)".to_string(),
        },
        RewriteRule {
            name: "law-quad-pillar-arch16-unification".to_string(),
            lhs: a(
                "verify",
                vec![
                    a(
                        "compose",
                        vec![
                            a(
                                "compose",
                                vec![
                                    a(
                                        "super_pareto_hybrid_rwkv7_qwen3",
                                        vec![
                                            l("prompt_locked_routed_head"),
                                            l("qwen3_8b_check_escalation"),
                                        ],
                                    ),
                                    a(
                                        "noise_projected_latent_256b",
                                        vec![
                                            l("alpha_res_zero_u_slot_256b"),
                                            l("multihop_filler_invariant"),
                                        ],
                                    ),
                                ],
                            ),
                            a(
                                "egglog_compressed_gen6_vm",
                                vec![l("rust_dsl"), l("gen6_egglog_subroutines")],
                            ),
                        ],
                    ),
                    a(
                        "egglog_formally_proved_consensus",
                        vec![
                            l("indent_preserved_native_ast"),
                            l("egglog_formal_egraph_prover"),
                        ],
                    ),
                ],
            ),
            rhs: a(
                "arch16_quad_pillar_verified_stack",
                vec![
                    l("prompt_locked_routed_head"),
                    l("alpha_res_zero_u_slot_256b"),
                    l("egglog_formal_egraph_prover"),
                    l("gen6_egglog_subroutines"),
                ],
            ),
            required_facts: vec![
                "cap:quad_pillar_unification".to_string(),
                "cap:noise_projected_latent_telepathy".to_string(),
                "cap:egglog_formal_equiv".to_string(),
                "cap:egglog_skill_compression".to_string(),
                "cap:prompt_locked_modular".to_string(),
                "cap:super_pareto_hybrid".to_string(),
            ],
            rationale: "Wave Z9 empirical law (Note 42): ADVANCE_ARCH16_QUAD_PILLAR_VERIFIED — 15x leap over Y8 Track C, 24/24 @ 1.553x E2E speedup + 24/24 formal Egglog equivalence proofs + -44.8% bytecode compression + 12/12 retention".to_string(),
        },
        // === Verified Sprint 6 Empirical Architectural Laws (Vault Notes 43-44: Waves E4b, R1, Z10) ===
        RewriteRule {
            name: "law-capped-think-syntactic-egglog-proof".to_string(),
            lhs: a(
                "verify",
                vec![
                    a("zero_check_self_verify", vec![l("unconstrained_896tok_thinking")]),
                    a("formal_verify", vec![l("egglog_formal_egraph_prover")]),
                ],
            ),
            rhs: a(
                "capped_think_syntactic_egglog_prover",
                vec![
                    l("two_stage_capped_think_256_448"),
                    l("egglog_formal_egraph_prover"),
                ],
            ),
            required_facts: vec![
                "cap:capped_think_egglog_syntactic_proofs".to_string(),
                "cap:egglog_formal_equiv".to_string(),
            ],
            rationale: "Wave E4->E4b empirical law (Note 43): 2-stage hard-capped thinking (256+448 tok) eliminates 62/64 empty-code truncations (0/40), jumps 2/32 -> 31/32 (96.9%, ADVANCE_BLIND_LOCKBOX, p=4.66e-10), fires first 5 live syntactic-diff Egglog rewrite proofs (15 rules, 71 unions each) and 7/8 E-class diff repairs with 0 false consensus".to_string(),
        },
        RewriteRule {
            name: "law-stacked-egglog-m3-overfitting-immunity".to_string(),
            lhs: a(
                "sleep_consolidate",
                vec![l("stacked_gen2_1form_sleep"), l("dev_traces")],
            ),
            rhs: a(
                "stacked_egglog_m3_immune_sleep",
                vec![
                    l("stacked_gen2_egglog_m3_shield"),
                    l("precedence_natural_printer"),
                ],
            ),
            required_facts: vec![
                "cap:stacked_egglog_m3_immunity".to_string(),
                "cap:egglog_precedence_sleep".to_string(),
            ],
            rationale: "Wave R1 empirical law (Note 44): across stacked Gen-0 -> Gen-1 -> Gen-2 sleep consolidation, Egglog M=3 prevents -25.0 pp catastrophic forgetting suffered by matched 1-form ablation (48/48 vs 36/48, p=2.44e-4; hidden VM +60/-0, p=8.67e-19; 0.0 birth drift, 12/12 retention)".to_string(),
        },
        RewriteRule {
            name: "law-hard-pinned-alpha-res-sleep-latent".to_string(),
            lhs: a(
                "compose",
                vec![
                    a(
                        "trained_latent_comms",
                        vec![l("rwkv7"), l("dev_val_selected_alpha_res")],
                    ),
                    a("sleep_consolidate", vec![l("egglog_m3_equiv_forms"), l("dev_traces")]),
                ],
            ),
            rhs: a(
                "hard_pinned_sleep_latent_26l_stack",
                vec![
                    l("hard_pinned_alpha_res_zero_26l"),
                    l("alpha_res_zero_u_slot_256b"),
                ],
            ),
            required_facts: vec![
                "cap:sleep_latent_compounding".to_string(),
                "cap:alpha_res_zero_hard_pin".to_string(),
                "cap:noise_projected_latent_telepathy".to_string(),
            ],
            rationale: "Wave Z10 empirical law (Note 44): structurally hard-pin alpha_res=0.0 (never select on in-distribution DEV-val) while compounding Egglog M=3 26L sleep with 256 B latent telepathy (18/32 ADVANCE_BLIND_LOCKBOX, p=3.81e-6, +4/-0 hidden VM tests over frozen 24L, 100% CF-A/CF-B parity, 0.0 birth drift, 12/12 retention)".to_string(),
        },
        // === Verified Sprint 7-9 & noble-lang @ 8ade7e1f Empirical Architectural Laws (Vault Notes 45-50) ===
        RewriteRule {
            name: "law-cluster-6144-o1-rwkv7-swarm".to_string(),
            lhs: a(
                "compose",
                vec![
                    a("loop_block", vec![l("kv_cache_linear_transformer_swarm")]),
                    a("fabric_transfer", vec![l("fabric_delta_s")]),
                ],
            ),
            rhs: a(
                "cluster_6144_o1_rwkv7_swarm",
                vec![l("rwkv7_o1_state_6144_cluster"), l("alpha_res_zero_u_slot_256b")],
            ),
            required_facts: vec![
                "cap:cluster_6144_swarm".to_string(),
                "cap:o1_mega_swarm".to_string(),
            ],
            rationale: "Wave S2/S3 empirical law (Notes 47 & 49): replace O(N) KV-cache transformer swarm wall (613 MB/agent @ 2K ctx) with O(1) RWKV-7 3-Spark cluster (6,144 simultaneous live agents, 7,360 tok/s, 99.03% 3-way overlap, 1,536-pair 256 B telepathy)".to_string(),
        },
        RewriteRule {
            name: "law-certified-rust-to-noble-lowering".to_string(),
            lhs: a(
                "verify",
                vec![
                    a("skill_vm", vec![l("zero_prior_direct_noble_synth")]),
                    a("formal_verify", vec![l("noble")]),
                ],
            ),
            rhs: a(
                "certified_rust_to_noble_lowered_vm",
                vec![l("rust_dsl_to_noble_cert_lowering"), l("noble")],
            ),
            required_facts: vec![
                "cap:noble_certified_lowering".to_string(),
                "cap:formal_verification".to_string(),
            ],
            rationale: "Wave N1->N2 empirical law (Notes 48 & 50): replace zero-prior direct Noble synthesis (0/60, 59/60 static stack rejections) with certified Rust-DSL/Steel->Noble compiler lowering (33/36 = 91.7%, p=2.33e-10, 100% noble-eq-trace/v1 + Egglog M=3 Noble sleep -0.473 nats)".to_string(),
        },
        RewriteRule {
            name: "law-noble-ngraph-cert3-egglog3-bv64".to_string(),
            lhs: a(
                "verify",
                vec![
                    a("egglog_compress", vec![l("unverified_bv64_dag_opt")]),
                    a("formal_verify", vec![l("noble")]),
                ],
            ),
            rhs: a(
                "noble_egglog3_ngraph_cert3_dag_opt",
                vec![l("egglog3_ngraph_cert3_13_bv64_rules"), l("noble")],
            ),
            required_facts: vec![
                "cap:noble_ngraph_cert3_egglog3".to_string(),
                "cap:formal_verification".to_string(),
            ],
            rationale: "noble-lang @ 8ade7e1f architectural law: sandboxed egglog 3.0.0 ngraph-opt worker paired with independent ngraph-cert/3 replay across 13 Lean 4.35-proved BV64 DAG rewrite rules (tokens 0..=15) and fail-closed EGG-CASE guards".to_string(),
        },
        RewriteRule {
            name: "law-hard-frontier-inkling-priority-diff-repair".to_string(),
            lhs: a(
                "verify",
                vec![
                    a("zero_check_self_verify", vec![l("qwen3_priority_single_round_frontier")]),
                    a("formal_verify", vec![l("egglog_formal_egraph_prover")]),
                ],
            ),
            rhs: a(
                "hard_frontier_inkling_diff_repair_stack",
                vec![l("inkling_priority_diff_repair_n88"), l("egglog_formal_egraph_prover")],
            ),
            required_facts: vec![
                "cap:hard_frontier_cross_model_repair".to_string(),
                "cap:hard_frontier_bench".to_string(),
            ],
            rationale: "Wave H1->H2 empirical law (Notes 48 & 50): Inkling-priority compile/public-check gating + live counterexample-guided cross-model differential repair lifts N=88 hard frontier to 70/88 (79.55% record, +5/-0 vs Inkling p1=0.031, 9/16 Multi-File Rust SWE, Qwen3 50->56/88 +6/-0 p2=0.031)".to_string(),
        },
        RewriteRule {
            name: "law-z11-r2-monotone-hardpin-stack".to_string(),
            lhs: a(
                "compose",
                vec![
                    a(
                        "hard_pinned_sleep_latent_26l_stack",
                        vec![l("hard_pinned_alpha_res_zero_26l"), l("alpha_res_zero_u_slot_256b")],
                    ),
                    a(
                        "stacked_egglog_m3_immune_sleep",
                        vec![l("stacked_gen2_egglog_m3_shield"), l("precedence_natural_printer")],
                    ),
                ],
            ),
            rhs: a(
                "z11_r2_monotone_hardpin_rsi_stack",
                vec![l("monotone_pure_prose_stacked_sleep"), l("hard_pinned_alpha_res_zero_26l")],
            ),
            required_facts: vec![
                "cap:hard_pinned_z11_sleep_latent".to_string(),
                "cap:monotone_stacked_rsi".to_string(),
            ],
            rationale: "Wave Z11+R2 empirical law (Note 45): structurally hard-pinned alpha_res=0.0 26L sleep+latent (27/32 = 84.4%, +6/-0 VM p=0.0156) fused with pure-prose monotone stacked Egglog sleep (0->8->15/48 & 48/48 Quad-Hybrid, 0.0 birth drift, 12/12 retention)".to_string(),
        },
    ]
}

/// Seed canonical Onix hybrid candidate terms from active Datalog capability tags,
/// run bounded Egglog equality saturation, extract minimal-cost hybrid architectures,
/// and export standard `.egg` source.
pub fn run_architecture_saturation(
    active_facts: &BTreeSet<String>,
) -> ArchitectureSaturationOutput {
    let mut egraph = EGraph::new();
    let cost_model = CostModel::default();
    let rules = build_onix_rewrite_rules();

    let a = RecExpr::app;
    let leaf = RecExpr::atom;

    let seeds: Vec<(&str, &str, RecExpr, Vec<&str>)> = vec![
        (
            "arch-01-retractable-sssm-bt-fabric",
            "Retractable RWKV-7 SSSM + Behavior-Tree + Fabric-Lab Delta-S Swarm",
            a(
                "compose",
                vec![
                    a(
                        "guard",
                        vec![
                            a("latent_comm", vec![leaf("delta_s"), leaf("bt_guard")]),
                            a("retract_guard", vec![leaf("mneme_lineage")]),
                        ],
                    ),
                    a("fabric_transfer", vec![leaf("fabric_delta_s")]),
                ],
            ),
            vec!["cap:retractable_state", "cap:state_exchange"],
        ),
        (
            "arch-02-quarantined-sleep-skill-loop",
            "Cryptographically Quarantined Skill-VM -> Sleep LoRA Consolidation",
            a(
                "compose",
                vec![
                    a("skill_vm", vec![leaf("rust_dsl")]),
                    a(
                        "guard",
                        vec![
                            a("sleep_consolidate", vec![leaf("dev_traces"), leaf("lora")]),
                            a("crypto_split_audit", vec![leaf("data_lab_sha256")]),
                        ],
                    ),
                ],
            ),
            vec!["cap:sleep_consolidation", "cap:split_quarantine"],
        ),
        (
            "arch-03-verified-growing-rwkv7-blind",
            "Zero-Init Growing RWKV-7 + Noble Formal Verification + Blind Lockbox Falsifier",
            a(
                "verify",
                vec![
                    a(
                        "verify",
                        vec![
                            a(
                                "compose",
                                vec![
                                    a("spawn_expert", vec![leaf("rwkv7"), leaf("zero_init")]),
                                    a("loop_block", vec![leaf("rwkv7")]),
                                ],
                            ),
                            a("formal_verify", vec![leaf("noble")]),
                        ],
                    ),
                    a("zero_chk_verify", vec![leaf("falsifier_swarm")]),
                ],
            ),
            vec!["cap:formal_verification", "cap:blind_lockbox"],
        ),
        (
            "arch-04-sandboxed-fused-sssm-bt",
            "Capability-Sandboxed Looped RWKV-7 + Latent Delta-S Behavior Tree",
            a(
                "guard",
                vec![
                    a(
                        "compose",
                        vec![
                            a("loop_block", vec![leaf("rwkv7")]),
                            a("latent_comm", vec![leaf("delta_s"), leaf("bt_guard")]),
                        ],
                    ),
                    a("cap_sandbox", vec![leaf("bounded_exec")]),
                ],
            ),
            vec!["cap:loop_horizon", "cap:capability_sandbox"],
        ),
        (
            "arch-05-formally-verified-rust-dsl-vm",
            "Blind-Certified Aeneas-Verified Rust-DSL Skill VM",
            a(
                "verify",
                vec![
                    a(
                        "verify",
                        vec![
                            a("skill_vm", vec![leaf("rust_dsl")]),
                            a("formal_verify", vec![leaf("aeneas")]),
                        ],
                    ),
                    a("zero_chk_verify", vec![leaf("falsifier_swarm")]),
                ],
            ),
            vec!["cap:formal_verification", "cap:blind_lockbox"],
        ),
        (
            "arch-06-seam-refactored-rust-dsl-sleep",
            "Vein Seam-Refactored Rust-DSL Skill Cache + Sleep Consolidation",
            a(
                "compose",
                vec![
                    a(
                        "compose",
                        vec![
                            a("skill_vm", vec![leaf("rust_dsl")]),
                            a("seam_refactor", vec![leaf("vein")]),
                        ],
                    ),
                    a("sleep_consolidate", vec![leaf("dev_traces"), leaf("lora")]),
                ],
            ),
            vec!["cap:structural_refactoring", "cap:sleep_consolidation"],
        ),
        (
            "arch-07-valence-attested-campaign-frontier",
            "Valence-Attested Campaign Frontier + Blind Falsifier Gate",
            a(
                "verify",
                vec![
                    a(
                        "verify",
                        vec![
                            a("bounded_frontier", vec![leaf("campaign_core")]),
                            a("evidence_ir", vec![leaf("valence")]),
                        ],
                    ),
                    a("zero_chk_verify", vec![leaf("falsifier_swarm")]),
                ],
            ),
            vec!["cap:evidence_ir", "cap:blind_lockbox"],
        ),
        (
            "arch-08-typed-steel-ucan-bridge",
            "Kamacite + Basalt UCAN-Guarded Steel/S-Expr Skill Interchange",
            a(
                "verify",
                vec![
                    a(
                        "guard",
                        vec![
                            a("skill_vm", vec![leaf("sexpr")]),
                            a("interchange_bridge", vec![leaf("kamacite_basalt")]),
                        ],
                    ),
                    a("zero_chk_verify", vec![leaf("falsifier_swarm")]),
                ],
            ),
            vec!["cap:typed_interchange", "cap:blind_lockbox"],
        ),
        (
            "arch-09-zero-drift-grow-rwkv7-24l-to-26l",
            "Wave Y5+Y1 Exact 0.0-Drift RWKV-7 24L -> 26L + Sparse Expert (+6.94% Params)",
            a(
                "zero_drift_grow",
                vec![leaf("rwkv7_24l"), leaf("layers_2l"), leaf("sparse_expert")],
            ),
            vec!["cap:zero_drift_growth"],
        ),
        (
            "arch-10-nullspace-sleep-routed-expert",
            "Wave Y5+Y1 Routed Sparse Expert + Nullspace LM-Head Sleep Consolidation (0 Regressions, 36/36 NLL Drop)",
            a(
                "sleep_consolidate",
                vec![
                    a(
                        "compose",
                        vec![leaf("routed_sparse_expert"), leaf("nullspace_lm_head")],
                    ),
                    leaf("dev_traces"),
                ],
            ),
            vec!["cap:nullspace_sleep_consolidation"],
        ),
        (
            "arch-11-frozen-rwkv7-discrete-swarm-comms",
            "Wave Z1-Z3 Frozen-Backbone RWKV-7 Comms: Prefer Compact Discrete Program/Text Over Post-Hoc Latent Bridge",
            a(
                "frozen_backbone_comms",
                vec![leaf("rwkv7"), leaf("post_hoc_latent_bridge")],
            ),
            vec!["cap:discrete_swarm_comms"],
        ),
        (
            "arch-12-zero-check-symmetric-dual-dsl-repair",
            "Wave X3-d/X3-e Zero-Check Symmetric Dual-DSL Counterexample Differential Repair (100% Precision)",
            a("zero_check_self_verify", vec![leaf("asymmetric_rust_sexpr")]),
            vec!["cap:zero_check_self_verify"],
        ),
        (
            "arch-13-prompt-locked-super-pareto-hybrid",
            "Wave Y6-v3 Prompt-Locked Modular RWKV-7 + Routed LM-Head + Qwen3-8B Super-Pareto Hybrid (25/36, 1.363x Faster)",
            a(
                "hybrid_accelerate",
                vec![
                    a(
                        "modular_compose",
                        vec![
                            leaf("rwkv7_26l_plus_6p94pct"),
                            leaf("token_wise_modular_shared_head"),
                        ],
                    ),
                    leaf("qwen3_8b_check_escalation"),
                ],
            ),
            vec!["cap:prompt_locked_modular", "cap:super_pareto_hybrid"],
        ),
        (
            "arch-14-multihop-trained-latent-telepathy",
            "Wave Z4-Z6 Layer-0 Trained K=4 Multi-Hop Latent Telepathy (+81.25 pp Over Live English Text, F=128 Filler Survival)",
            a(
                "trained_latent_comms",
                vec![leaf("rwkv7"), leaf("post_hoc_latent_bridge")],
            ),
            vec!["cap:trained_latent_telepathy", "cap:multihop_latent_supremacy"],
        ),
        (
            "arch-15-cross-model-blind-zero-check-consensus",
            "Wave X5 Falsification-Driven Cross-Model Dual-Language Zero-Check Consensus (Eliminating Same-Model Correlated Errors)",
            a(
                "verify",
                vec![
                    a("zero_check_self_verify", vec![leaf("same_model_dual_dsl")]),
                    a("zero_chk_verify", vec![leaf("falsifier_swarm")]),
                ],
            ),
            vec!["cap:cross_model_zero_check", "cap:blind_lockbox"],
        ),
        (
            "arch-16-tri-pillar-telepathic-modular-super-pareto",
            "Cross-Pillar Sprint-2 Synthesis: Prompt-Locked Modular Super-Pareto Hybrid + Multi-Hop K=4 Latent Telepathy + Cross-Model Zero-Check Consensus",
            a(
                "verify",
                vec![
                    a(
                        "compose",
                        vec![
                            a(
                                "hybrid_accelerate",
                                vec![
                                    a(
                                        "modular_compose",
                                        vec![
                                            leaf("rwkv7_26l_plus_6p94pct"),
                                            leaf("token_wise_modular_shared_head"),
                                        ],
                                    ),
                                    leaf("qwen3_8b_check_escalation"),
                                ],
                            ),
                            a(
                                "trained_latent_comms",
                                vec![leaf("rwkv7"), leaf("post_hoc_latent_bridge")],
                            ),
                        ],
                    ),
                    a("zero_check_self_verify", vec![leaf("same_model_dual_dsl")]),
                ],
            ),
            vec![
                "cap:prompt_locked_modular",
                "cap:super_pareto_hybrid",
                "cap:trained_latent_telepathy",
                "cap:multihop_latent_supremacy",
                "cap:cross_model_zero_check",
            ],
        ),
        (
            "arch-17-noise-projected-256b-latent-beyond-text",
            "Wave Z7->Z8 Noise-Projected alpha_res=0.0 + u_slot 256 B Latent (10/32 -> 29/32 OOD, Beats 16/32-Tok 2-Shot Text & 14.7x Faster Compose)",
            a(
                "trained_latent_comms",
                vec![leaf("rwkv7"), leaf("unprojected_linear_latent_ridge")],
            ),
            vec!["cap:noise_projected_latent_telepathy"],
        ),
        (
            "arch-18-egglog-formal-blind-zero-check-v4-v5",
            "Wave X7->E1->E4 Live Pure-Rust Egglog Formal Dual-AST Equivalence (ADVANCE_BLIND_LOCKBOX: 24/24 & 27/32 Formal Proofs, 0 False Consensus, Catches Silent Qwen3-8B Bugs)",
            a(
                "verify",
                vec![
                    a(
                        "verify",
                        vec![
                            a("zero_check_self_verify", vec![leaf("same_model_dual_dsl")]),
                            a("formal_verify", vec![leaf("egglog_formal_egraph_prover")]),
                        ],
                    ),
                    a("zero_chk_verify", vec![leaf("falsifier_swarm")]),
                ],
            ),
            vec![
                "cap:cross_model_zero_check",
                "cap:egglog_formal_equiv",
                "cap:blind_lockbox",
            ],
        ),
        (
            "arch-19-precedence-egglog-m3-sleep-gen6-vm",
            "Wave E2->E3 Precedence-Aware M=3 Egglog Sleep Consolidation (+38.9 pp, 34/36, p=6.10e-5, 12/12 Ret) + Gen-6 Bytecode Skill Compression (-47.3% to -48.5%)",
            a(
                "compose",
                vec![
                    a(
                        "sleep_consolidate",
                        vec![
                            a(
                                "compose",
                                vec![
                                    leaf("full_paren_sleep_printer"),
                                    leaf("egglog_m3_equiv_forms"),
                                ],
                            ),
                            leaf("dev_traces"),
                        ],
                    ),
                    a(
                        "compose",
                        vec![
                            a("skill_vm", vec![leaf("rust_dsl")]),
                            a("egglog_compress", vec![leaf("gen6_egglog_subroutines")]),
                        ],
                    ),
                ],
            ),
            vec!["cap:egglog_precedence_sleep", "cap:egglog_skill_compression"],
        ),
        (
            "arch-20-arch16-quad-pillar-verified-unification",
            "Wave Z9 Full arch-16 Quad-Pillar Unification (ADVANCE_ARCH16_QUAD_PILLAR_VERIFIED: 26L E=3 Modular + 256 B Latent + 1.553x Qwen3 Hybrid + 24/24 Formal Egglog Proofs & -44.8% Bytecode)",
            a(
                "verify",
                vec![
                    a(
                        "compose",
                        vec![
                            a(
                                "compose",
                                vec![
                                    a(
                                        "hybrid_accelerate",
                                        vec![
                                            a(
                                                "modular_compose",
                                                vec![
                                                    leaf("rwkv7_26l_plus_6p94pct"),
                                                    leaf("token_wise_modular_shared_head"),
                                                ],
                                            ),
                                            leaf("qwen3_8b_check_escalation"),
                                        ],
                                    ),
                                    a(
                                        "trained_latent_comms",
                                        vec![
                                            leaf("rwkv7"),
                                            leaf("unprojected_linear_latent_ridge"),
                                        ],
                                    ),
                                ],
                            ),
                            a(
                                "compose",
                                vec![
                                    a("skill_vm", vec![leaf("rust_dsl")]),
                                    a("egglog_compress", vec![leaf("gen6_egglog_subroutines")]),
                                ],
                            ),
                        ],
                    ),
                    a(
                        "verify",
                        vec![
                            a("zero_check_self_verify", vec![leaf("same_model_dual_dsl")]),
                            a("formal_verify", vec![leaf("egglog_formal_egraph_prover")]),
                        ],
                    ),
                ],
            ),
            vec![
                "cap:quad_pillar_unification",
                "cap:prompt_locked_modular",
                "cap:super_pareto_hybrid",
                "cap:noise_projected_latent_telepathy",
                "cap:cross_model_zero_check",
                "cap:egglog_formal_equiv",
                "cap:egglog_skill_compression",
            ],
        ),
        (
            "arch-21-capped-think-syntactic-egglog-v6",
            "Wave E4b 2-Stage Hard-Capped Thinking (256+448) + Live Syntactic-Diff Egglog Rewrite Proofs (31/32, 0/40 Truncations, 5 Syn-Diff Proofs, 7/8 E-Class Repairs)",
            a(
                "verify",
                vec![
                    a("zero_check_self_verify", vec![leaf("unconstrained_896tok_thinking")]),
                    a("formal_verify", vec![leaf("egglog_formal_egraph_prover")]),
                ],
            ),
            vec![
                "cap:capped_think_egglog_syntactic_proofs",
                "cap:egglog_formal_equiv",
            ],
        ),
        (
            "arch-22-stacked-egglog-m3-overfitting-shield",
            "Wave R1 Stacked Gen-0->Gen-1->Gen-2 Egglog M=3 Sleep Overfitting Immunity (+25.0 pp vs 1-Form Ablation, 48/48, p=2.44e-4, 0.0 Birth Drift, 12/12 Ret)",
            a(
                "sleep_consolidate",
                vec![leaf("stacked_gen2_1form_sleep"), leaf("dev_traces")],
            ),
            vec![
                "cap:stacked_egglog_m3_immunity",
                "cap:egglog_precedence_sleep",
            ],
        ),
        (
            "arch-23-hard-pinned-sleep-latent-compounding",
            "Wave Z10 Hard-Pinned alpha_res=0.0 + Egglog M=3 26L Sleep + 256 B Latent Telepathy (18/32 ADVANCE_BLIND_LOCKBOX, +4/-0 VM Sleep Compounding, 100% CF Parity)",
            a(
                "compose",
                vec![
                    a(
                        "trained_latent_comms",
                        vec![leaf("rwkv7"), leaf("dev_val_selected_alpha_res")],
                    ),
                    a("sleep_consolidate", vec![leaf("egglog_m3_equiv_forms"), leaf("dev_traces")]),
                ],
            ),
            vec![
                "cap:sleep_latent_compounding",
                "cap:alpha_res_zero_hard_pin",
                "cap:noise_projected_latent_telepathy",
            ],
        ),
        (
            "arch-24-cluster-6144-o1-rwkv7-swarm",
            "Wave S2/S3 3-Spark 6,144-Agent O(1) RWKV-7 Cluster (7,360 tok/s, 99.03% Overlap, 1,536-Pair 256 B Telepathy)",
            a(
                "compose",
                vec![
                    a("loop_block", vec![leaf("kv_cache_linear_transformer_swarm")]),
                    a("fabric_transfer", vec![leaf("fabric_delta_s")]),
                ],
            ),
            vec!["cap:cluster_6144_swarm", "cap:o1_mega_swarm"],
        ),
        (
            "arch-25-certified-rust-to-noble-lowering",
            "Wave N1->N2 Certified Rust-DSL/Steel -> Noble Lowering (33/36 = 91.7%, 100% noble-eq-trace/v1, Egglog M=3 Sleep -0.473 Nats)",
            a(
                "verify",
                vec![
                    a("skill_vm", vec![leaf("zero_prior_direct_noble_synth")]),
                    a("formal_verify", vec![leaf("noble")]),
                ],
            ),
            vec!["cap:noble_certified_lowering", "cap:formal_verification"],
        ),
        (
            "arch-26-noble-ngraph-cert3-egglog3-bv64",
            "noble-lang @ 8ade7e1f Sandboxed egglog 3.0.0 ngraph-opt + ngraph-cert/3 13 Lean 4.35-Proved BV64 DAG Rewrite Verifier",
            a(
                "verify",
                vec![
                    a("egglog_compress", vec![leaf("unverified_bv64_dag_opt")]),
                    a("formal_verify", vec![leaf("noble")]),
                ],
            ),
            vec!["cap:noble_ngraph_cert3_egglog3", "cap:formal_verification"],
        ),
        (
            "arch-27-hard-frontier-inkling-priority-diff-repair",
            "Wave H1->H2 Hard Frontier N=88 Inkling-Priority Counterexample Diff-Repair (70/88 = 79.55% Record, 9/16 Rust SWE, Qwen3 +6/-0)",
            a(
                "verify",
                vec![
                    a("zero_check_self_verify", vec![leaf("qwen3_priority_single_round_frontier")]),
                    a("formal_verify", vec![leaf("egglog_formal_egraph_prover")]),
                ],
            ),
            vec!["cap:hard_frontier_cross_model_repair", "cap:hard_frontier_bench"],
        ),
        (
            "arch-28-z11-r2-monotone-hardpin-stack",
            "Wave Z11 Hard-Pinned alpha_res=0.0 27/32 (+6/-0 VM Sleep) + Wave R2 Pure-Prose Monotone Stacked RSI (0->8->15/48 & 48/48 Quad-Hybrid)",
            a(
                "compose",
                vec![
                    a(
                        "hard_pinned_sleep_latent_26l_stack",
                        vec![leaf("hard_pinned_alpha_res_zero_26l"), leaf("alpha_res_zero_u_slot_256b")],
                    ),
                    a(
                        "stacked_egglog_m3_immune_sleep",
                        vec![leaf("stacked_gen2_egglog_m3_shield"), leaf("precedence_natural_printer")],
                    ),
                ],
            ),
            vec!["cap:hard_pinned_z11_sleep_latent", "cap:monotone_stacked_rsi"],
        ),
    ];

    let mut seeded_roots = Vec::new();
    for (cid, label, expr, req_tags) in &seeds {
        let root_id = egraph.add_expr(expr);
        let init_cost = cost_model.expr_cost(expr);
        seeded_roots.push((
            *cid,
            *label,
            expr.clone(),
            root_id,
            init_cost,
            req_tags.clone(),
        ));
    }

    let stats = egraph.saturate(&rules, active_facts, 16, 4096);

    let mut extracted_hybrids = Vec::new();
    for (cid, label, init_expr, root_id, init_cost, req_tags) in seeded_roots {
        if let Some((best_cost, best_expr)) = egraph.extract_best(&cost_model, root_id) {
            let supporting: Vec<String> = req_tags
                .into_iter()
                .filter(|t| active_facts.contains(*t))
                .map(ToString::to_string)
                .collect();
            extracted_hybrids.push(ExtractedHybrid {
                candidate_id: cid.to_string(),
                label: label.to_string(),
                initial_sexpr: init_expr.to_sexpr(),
                extracted_sexpr: best_expr.to_sexpr(),
                initial_cost: init_cost,
                extracted_cost: best_cost,
                cost_saving: init_cost.saturating_sub(best_cost),
                eclass_id: egraph.find(root_id).0,
                supporting_facts: supporting,
            });
        }
    }

    // Rank deterministically by highest cost saving, then lowest extracted cost, then candidate_id.
    extracted_hybrids.sort_by(|a, b| {
        b.cost_saving
            .cmp(&a.cost_saving)
            .then_with(|| a.extracted_cost.cmp(&b.extracted_cost))
            .then_with(|| a.candidate_id.cmp(&b.candidate_id))
    });

    let egglog_source = export_egglog_source(&rules, &seeds, active_facts, &extracted_hybrids);
    ArchitectureSaturationOutput {
        stats,
        extracted_hybrids,
        egglog_source,
    }
}

fn export_egglog_source(
    rules: &[RewriteRule],
    seeds: &[(&str, &str, RecExpr, Vec<&str>)],
    active_facts: &BTreeSet<String>,
    extracted: &[ExtractedHybrid],
) -> String {
    let mut out = String::new();
    out.push_str(
        "; Generated deterministically by OnixResearch/research-lab (vault-reconciler-v1)\n",
    );
    out.push_str(
        "; Egglog E-Graph Equality Saturation Rules & Seeded Onix RSI Architecture Terms\n\n",
    );

    out.push_str("(datatype Arch\n");
    out.push_str("  (rwkv7) (inkling2) (sexpr) (rust_dsl) (dev_traces) (lora)\n");
    out.push_str("  (delta_s) (bt_guard) (zero_init) (noble) (aeneas) (falsifier_swarm)\n");
    out.push_str("  (mneme_lineage) (data_lab_sha256) (campaign_core) (systems_rlm)\n");
    out.push_str("  (fabric_delta_s) (bounded_exec) (vein) (valence) (kamacite_basalt)\n");
    out.push_str(
        "  (rwkv7_24l) (layers_2l) (sparse_expert) (rwkv7_26l_plus_6p94pct) (birth_drift_zero)\n",
    );
    out.push_str("  (routed_sparse_expert) (nullspace_lm_head) (post_hoc_latent_bridge)\n");
    out.push_str(
        "  (compact_discrete_program_or_text) (asymmetric_rust_sexpr) (symmetric_dual_dsl)\n",
    );
    out.push_str("  (python_subset_dsl) (sleep_prefix_state_ungated)\n");
    out.push_str("  (token_wise_modular_shared_head) (prompt_locked_routed_head) (qwen3_8b_check_escalation)\n");
    out.push_str(
        "  (k4_soft_thought_telepathy) (multihop_filler_invariant) (same_model_dual_dsl)\n",
    );
    out.push_str("  (cross_model_dual_dsl) (model_a_rust_dsl) (model_b_py_dsl)\n");
    out.push_str("  (unprojected_linear_latent_ridge) (alpha_res_zero_u_slot_256b) (fewshot_budgeted_text_32tok)\n");
    out.push_str(
        "  (bespoke_ood_spec_ir) (flat_zero_indent_prose) (indent_preserved_native_ast)\n",
    );
    out.push_str(
        "  (egglog_formal_egraph_prover) (full_paren_sleep_printer) (precedence_natural_printer)\n",
    );
    out.push_str("  (egglog_m3_equiv_forms) (gen6_egglog_subroutines)\n");
    out.push_str("  (unconstrained_896tok_thinking) (two_stage_capped_think_256_448)\n");
    out.push_str("  (stacked_gen2_1form_sleep) (stacked_gen2_egglog_m3_shield)\n");
    out.push_str("  (dev_val_selected_alpha_res) (hard_pinned_alpha_res_zero_26l)\n");
    out.push_str("  (kv_cache_linear_transformer_swarm) (rwkv7_o1_state_6144_cluster)\n");
    out.push_str("  (zero_prior_direct_noble_synth) (rust_dsl_to_noble_cert_lowering)\n");
    out.push_str("  (unverified_bv64_dag_opt) (egglog3_ngraph_cert3_13_bv64_rules)\n");
    out.push_str("  (qwen3_priority_single_round_frontier) (inkling_priority_diff_repair_n88)\n");
    out.push_str("  (monotone_pure_prose_stacked_sleep)\n");
    out.push_str("  (loop_block Arch)\n");
    out.push_str("  (skill_vm Arch)\n");
    out.push_str("  (sleep_consolidate Arch Arch)\n");
    out.push_str("  (latent_comm Arch Arch)\n");
    out.push_str("  (spawn_expert Arch Arch)\n");
    out.push_str("  (zero_drift_grow Arch Arch Arch)\n");
    out.push_str("  (frozen_backbone_comms Arch Arch)\n");
    out.push_str("  (zero_check_self_verify Arch)\n");
    out.push_str("  (modular_compose Arch Arch)\n");
    out.push_str("  (hybrid_accelerate Arch Arch)\n");
    out.push_str("  (trained_latent_comms Arch Arch)\n");
    out.push_str("  (egglog_compress Arch)\n");
    out.push_str("  (formal_verify Arch)\n");
    out.push_str("  (zero_chk_verify Arch)\n");
    out.push_str("  (retract_guard Arch)\n");
    out.push_str("  (crypto_split_audit Arch)\n");
    out.push_str("  (bounded_frontier Arch)\n");
    out.push_str("  (saga_offload Arch)\n");
    out.push_str("  (fabric_transfer Arch)\n");
    out.push_str("  (cap_sandbox Arch)\n");
    out.push_str("  (seam_refactor Arch)\n");
    out.push_str("  (evidence_ir Arch)\n");
    out.push_str("  (interchange_bridge Arch)\n");
    out.push_str("  (compose Arch Arch)\n");
    out.push_str("  (guard Arch Arch)\n");
    out.push_str("  (verify Arch Arch)\n");
    out.push_str("  (fused_sssm_bt Arch Arch)\n");
    out.push_str("  (consolidated_skill_loop Arch Arch)\n");
    out.push_str("  (verified_growing_rwkv7 Arch Arch)\n");
    out.push_str("  (retractable_latent_bt Arch Arch)\n");
    out.push_str("  (blind_certified Arch Arch)\n");
    out.push_str("  (quarantined_sleep_lora Arch Arch)\n");
    out.push_str("  (formally_verified_skill_vm Arch Arch)\n");
    out.push_str("  (fabric_retractable_swarm Arch Arch)\n");
    out.push_str("  (sandboxed_rsi_loop Arch Arch)\n");
    out.push_str("  (valence_attested_frontier Arch Arch)\n");
    out.push_str("  (seam_refactored_skill_vm Arch Arch)\n");
    out.push_str("  (typed_steel_bridge Arch Arch)\n");
    out.push_str("  (exact_zero_drift_grown_26l Arch Arch)\n");
    out.push_str("  (zero_regression_sleep_consolidated Arch Arch)\n");
    out.push_str("  (counterexample_repaired_consensus_100pct Arch Arch)\n");
    out.push_str("  (prompt_locked_modular_rwkv7 Arch Arch)\n");
    out.push_str("  (super_pareto_hybrid_rwkv7_qwen3 Arch Arch)\n");
    out.push_str("  (trained_multihop_latent_telepathy Arch Arch)\n");
    out.push_str("  (cross_model_zero_check_consensus Arch Arch)\n");
    out.push_str("  (tri_pillar_autonomous_rsi_stack Arch Arch Arch)\n");
    out.push_str("  (noise_projected_latent_256b Arch Arch)\n");
    out.push_str("  (egglog_formally_proved_consensus Arch Arch)\n");
    out.push_str("  (egglog_compressed_gen6_vm Arch Arch)\n");
    out.push_str("  (precedence_egglog_m3_sleep Arch Arch)\n");
    out.push_str("  (arch16_quad_pillar_verified_stack Arch Arch Arch Arch)\n");
    out.push_str("  (capped_think_syntactic_egglog_prover Arch Arch)\n");
    out.push_str("  (stacked_egglog_m3_immune_sleep Arch Arch)\n");
    out.push_str("  (hard_pinned_sleep_latent_26l_stack Arch Arch)\n");
    out.push_str("  (cluster_6144_o1_rwkv7_swarm Arch Arch)\n");
    out.push_str("  (certified_rust_to_noble_lowered_vm Arch Arch)\n");
    out.push_str("  (noble_egglog3_ngraph_cert3_dag_opt Arch Arch)\n");
    out.push_str("  (hard_frontier_inkling_diff_repair_stack Arch Arch)\n");
    out.push_str("  (z11_r2_monotone_hardpin_rsi_stack Arch Arch))\n\n");

    out.push_str("(relation active_capability (String))\n");
    for fact in active_facts {
        out.push_str(&format!("(active_capability \"{fact}\")\n"));
    }
    out.push('\n');

    out.push_str("; === Rewrite Rules ===\n");
    for rule in rules {
        out.push_str(&format!("; [{}] {}\n", rule.name, rule.rationale));
        if rule.required_facts.is_empty() {
            out.push_str(&format!(
                "(rewrite {} {})\n",
                rule.lhs.to_egg_sexpr(),
                rule.rhs.to_egg_sexpr()
            ));
        } else {
            let conds: Vec<String> = rule
                .required_facts
                .iter()
                .map(|f| format!("(active_capability \"{f}\")"))
                .collect();
            out.push_str(&format!(
                "(rewrite {} {} :when ({}))\n",
                rule.lhs.to_egg_sexpr(),
                rule.rhs.to_egg_sexpr(),
                conds.join(" ")
            ));
        }
    }
    out.push('\n');

    out.push_str("; === Seeded Candidate Architectures ===\n");
    for (cid, label, expr, _) in seeds {
        out.push_str(&format!("; {cid}: {label}\n"));
        out.push_str(&format!("(let {cid} {})\n", to_egg_term(expr)));
    }
    out.push_str("\n(run 16)\n\n");

    out.push_str("; === Extracted Minimal-Cost Architectures ===\n");
    for h in extracted {
        out.push_str(&format!(
            "; {} | cost {} -> {} (saving -{}) | {}\n",
            h.candidate_id, h.initial_cost, h.extracted_cost, h.cost_saving, h.extracted_sexpr
        ));
    }

    out
}

fn to_egg_term(expr: &RecExpr) -> String {
    match expr {
        RecExpr::Atom(s) => format!("({s})"),
        RecExpr::App(op, args) if args.is_empty() => format!("({op})"),
        RecExpr::App(op, args) => {
            let parts: Vec<String> = args.iter().map(to_egg_term).collect();
            format!("({op} {})", parts.join(" "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn congruence_closure_merges_parent_nodes() {
        let mut eg = EGraph::new();
        let a = eg.add(ENode::leaf("a"));
        let b = eg.add(ENode::leaf("b"));
        let fa = eg.add(ENode::app("f", vec![a]));
        let fb = eg.add(ENode::app("f", vec![b]));
        assert_ne!(eg.find(fa), eg.find(fb));

        eg.union(a, b);
        eg.rebuild();
        assert_eq!(eg.find(a), eg.find(b));
        assert_eq!(eg.find(fa), eg.find(fb));
    }

    #[test]
    fn datalog_guarded_rewrite_only_fires_when_fact_present() {
        let rules = build_onix_rewrite_rules();
        let expr = RecExpr::app(
            "guard",
            vec![
                RecExpr::app(
                    "latent_comm",
                    vec![RecExpr::atom("delta_s"), RecExpr::atom("bt_guard")],
                ),
                RecExpr::app("retract_guard", vec![RecExpr::atom("mneme_lineage")]),
            ],
        );
        let cost = CostModel::default();

        // Without cap:retractable_state, fusion must NOT fire.
        let mut eg_no_fact = EGraph::new();
        let r1 = eg_no_fact.add_expr(&expr);
        let empty = BTreeSet::new();
        eg_no_fact.saturate(&rules, &empty, 6, 512);
        let (c1, e1) = eg_no_fact.extract_best(&cost, r1).unwrap();
        assert!(!e1.to_sexpr().contains("retractable_latent_bt"));

        // With cap:retractable_state, fusion fires and strictly reduces cost!
        let mut eg_with_fact = EGraph::new();
        let r2 = eg_with_fact.add_expr(&expr);
        let mut facts = BTreeSet::new();
        facts.insert("cap:retractable_state".to_string());
        let stats = eg_with_fact.saturate(&rules, &facts, 6, 512);
        assert!(stats.unions_performed >= 1);
        let (c2, e2) = eg_with_fact.extract_best(&cost, r2).unwrap();
        assert!(e2.to_sexpr().contains("retractable_latent_bt"));
        assert!(c2 < c1, "expected fused cost {c2} < unfused cost {c1}");
    }

    #[test]
    fn architecture_saturation_extracts_strictly_cheaper_hybrids() {
        let mut facts = BTreeSet::new();
        for cap in [
            "cap:loop_horizon",
            "cap:retractable_state",
            "cap:sleep_consolidation",
            "cap:split_quarantine",
            "cap:formal_verification",
            "cap:blind_lockbox",
            "cap:state_exchange",
            "cap:capability_sandbox",
            "cap:evidence_ir",
            "cap:structural_refactoring",
            "cap:typed_interchange",
            "cap:zero_drift_growth",
            "cap:nullspace_sleep_consolidation",
            "cap:discrete_swarm_comms",
            "cap:zero_check_self_verify",
            "cap:prompt_locked_modular",
            "cap:super_pareto_hybrid",
            "cap:trained_latent_telepathy",
            "cap:multihop_latent_supremacy",
            "cap:cross_model_zero_check",
            "cap:noise_projected_latent_telepathy",
            "cap:indent_preserved_specs",
            "cap:egglog_formal_equiv",
            "cap:egglog_skill_compression",
            "cap:egglog_precedence_sleep",
            "cap:quad_pillar_unification",
            "cap:capped_think_egglog_syntactic_proofs",
            "cap:stacked_egglog_m3_immunity",
            "cap:sleep_latent_compounding",
            "cap:alpha_res_zero_hard_pin",
            "cap:cluster_6144_swarm",
            "cap:o1_mega_swarm",
            "cap:noble_certified_lowering",
            "cap:noble_ngraph_cert3_egglog3",
            "cap:hard_frontier_cross_model_repair",
            "cap:hard_frontier_bench",
            "cap:hard_pinned_z11_sleep_latent",
            "cap:monotone_stacked_rsi",
        ] {
            facts.insert(cap.to_string());
        }
        let out = run_architecture_saturation(&facts);
        assert!(out.stats.eclasses > 10);
        assert!(out.stats.enodes > out.stats.eclasses);
        assert!(out.stats.saturated_cleanly);
        assert!(out.extracted_hybrids.iter().all(|h| h.cost_saving > 0));
        assert!(out.egglog_source.contains("(datatype Arch"));

        // Verify all 4 Vault Notes 26-28 empirical laws extract cleanly with strict cost savings.
        let by_id: BTreeMap<&str, &ExtractedHybrid> = out
            .extracted_hybrids
            .iter()
            .map(|h| (h.candidate_id.as_str(), h))
            .collect();

        let grow = by_id["arch-09-zero-drift-grow-rwkv7-24l-to-26l"];
        assert!(grow.extracted_sexpr.contains("exact_zero_drift_grown_26l"));
        assert!(grow.cost_saving > 0);

        let sleep = by_id["arch-10-nullspace-sleep-routed-expert"];
        assert!(sleep
            .extracted_sexpr
            .contains("zero_regression_sleep_consolidated"));
        assert!(sleep.cost_saving > 0);

        let comms = by_id["arch-11-frozen-rwkv7-discrete-swarm-comms"];
        assert!(comms
            .extracted_sexpr
            .contains("compact_discrete_program_or_text"));
        assert!(!comms.extracted_sexpr.contains("post_hoc_latent_bridge"));
        assert!(comms.cost_saving > 0);

        let diff_repair = by_id["arch-12-zero-check-symmetric-dual-dsl-repair"];
        assert!(diff_repair
            .extracted_sexpr
            .contains("counterexample_repaired_consensus_100pct"));
        assert!(diff_repair.extracted_sexpr.contains("python_subset_dsl"));

        // Verify all 4 Sprint-2 Vault Notes 29-35 empirical laws extract cleanly with strict savings.
        let super_pareto = by_id["arch-13-prompt-locked-super-pareto-hybrid"];
        assert!(super_pareto
            .extracted_sexpr
            .contains("super_pareto_hybrid_rwkv7_qwen3"));
        assert!(super_pareto.cost_saving > 0);

        let telepathy = by_id["arch-14-multihop-trained-latent-telepathy"];
        assert!(telepathy
            .extracted_sexpr
            .contains("trained_multihop_latent_telepathy"));
        assert!(telepathy.cost_saving > 0);

        let cross_model = by_id["arch-15-cross-model-blind-zero-check-consensus"];
        assert!(cross_model
            .extracted_sexpr
            .contains("cross_model_zero_check_consensus"));
        assert!(cross_model.cost_saving > 0);

        let tri_pillar = by_id["arch-16-tri-pillar-telepathic-modular-super-pareto"];
        assert!(tri_pillar
            .extracted_sexpr
            .contains("tri_pillar_autonomous_rsi_stack"));
        assert!(tri_pillar.cost_saving > 0);
        assert!(diff_repair.cost_saving > 0);

        // Verify all 4 Sprint 3-5 Vault Notes 36-42 empirical laws extract cleanly with strict savings.
        let z8_latent = by_id["arch-17-noise-projected-256b-latent-beyond-text"];
        assert!(z8_latent
            .extracted_sexpr
            .contains("noise_projected_latent_256b"));
        assert!(z8_latent.cost_saving > 0);

        let e1_formal = by_id["arch-18-egglog-formal-blind-zero-check-v4-v5"];
        assert!(e1_formal
            .extracted_sexpr
            .contains("egglog_formally_proved_consensus"));
        assert!(e1_formal.cost_saving > 0);

        let e3_sleep_gen6 = by_id["arch-19-precedence-egglog-m3-sleep-gen6-vm"];
        assert!(e3_sleep_gen6
            .extracted_sexpr
            .contains("precedence_egglog_m3_sleep"));
        assert!(e3_sleep_gen6
            .extracted_sexpr
            .contains("egglog_compressed_gen6_vm"));
        assert!(e3_sleep_gen6.cost_saving > 0);

        let z9_quad = by_id["arch-20-arch16-quad-pillar-verified-unification"];
        assert!(z9_quad
            .extracted_sexpr
            .contains("arch16_quad_pillar_verified_stack"));
        assert!(z9_quad.cost_saving > tri_pillar.cost_saving);

        // Verify all 3 Sprint 6 Vault Notes 43-44 empirical laws extract cleanly with strict savings.
        let e4b_capped = by_id["arch-21-capped-think-syntactic-egglog-v6"];
        assert!(e4b_capped
            .extracted_sexpr
            .contains("capped_think_syntactic_egglog_prover"));
        assert!(e4b_capped.cost_saving > 0);

        let r1_stacked = by_id["arch-22-stacked-egglog-m3-overfitting-shield"];
        assert!(r1_stacked
            .extracted_sexpr
            .contains("stacked_egglog_m3_immune_sleep"));
        assert!(r1_stacked.cost_saving > 0);

        let z10_hardpin = by_id["arch-23-hard-pinned-sleep-latent-compounding"];
        assert!(z10_hardpin
            .extracted_sexpr
            .contains("hard_pinned_sleep_latent_26l_stack"));
        assert!(z10_hardpin.cost_saving > 0);

        // Verify all 5 Sprint 7-9 + noble-lang @ 8ade7e1f empirical laws extract cleanly.
        for (cid, needle) in [
            (
                "arch-24-cluster-6144-o1-rwkv7-swarm",
                "cluster_6144_o1_rwkv7_swarm",
            ),
            (
                "arch-25-certified-rust-to-noble-lowering",
                "certified_rust_to_noble_lowered_vm",
            ),
            (
                "arch-26-noble-ngraph-cert3-egglog3-bv64",
                "noble_egglog3_ngraph_cert3_dag_opt",
            ),
            (
                "arch-27-hard-frontier-inkling-priority-diff-repair",
                "hard_frontier_inkling_diff_repair_stack",
            ),
            (
                "arch-28-z11-r2-monotone-hardpin-stack",
                "z11_r2_monotone_hardpin_rsi_stack",
            ),
        ] {
            let h = by_id[cid];
            assert!(
                h.extracted_sexpr.contains(needle),
                "{cid} => {}",
                h.extracted_sexpr
            );
            assert!(h.cost_saving > 0, "{cid} saving must be > 0");
        }
    }

    #[test]
    fn rust_dsl_skill_vm_strictly_cheaper_than_sexpr_on_rwkv7() {
        let cost = CostModel::default();
        let rust_dsl = RecExpr::app("skill_vm", vec![RecExpr::atom("rust_dsl")]);
        let sexpr = RecExpr::app("skill_vm", vec![RecExpr::atom("sexpr")]);
        assert!(cost.expr_cost(&rust_dsl) < cost.expr_cost(&sexpr));
    }

    #[test]
    fn wave_z3_and_y5_cost_ordering_laws_hold() {
        let cost = CostModel::default();
        let discrete = RecExpr::app(
            "frozen_backbone_comms",
            vec![
                RecExpr::atom("rwkv7"),
                RecExpr::atom("compact_discrete_program_or_text"),
            ],
        );
        let post_hoc_latent = RecExpr::app(
            "frozen_backbone_comms",
            vec![
                RecExpr::atom("rwkv7"),
                RecExpr::atom("post_hoc_latent_bridge"),
            ],
        );
        assert!(cost.expr_cost(&discrete) < cost.expr_cost(&post_hoc_latent));

        let nullspace_sleep = RecExpr::app(
            "zero_regression_sleep_consolidated",
            vec![
                RecExpr::atom("routed_sparse_expert"),
                RecExpr::atom("nullspace_lm_head"),
            ],
        );
        let ungated_prefix = RecExpr::app(
            "sleep_consolidate",
            vec![
                RecExpr::atom("sleep_prefix_state_ungated"),
                RecExpr::atom("dev_traces"),
            ],
        );
        assert!(cost.expr_cost(&nullspace_sleep) < cost.expr_cost(&ungated_prefix));
    }
}
