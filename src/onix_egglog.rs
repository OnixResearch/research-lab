//! Reusable Canonical Pure-Rust Egglog Core (`onix_egglog`).
//!
//! Self-contained, zero-dependency, `#![forbid(unsafe_code)]` public library facade
//! wrapping `research-lab`'s stratified semi-naive Datalog engine (`DatalogEngine`),
//! congruence-closure `EGraph` equality saturation, bottom-up minimal-cost extraction,
//! formal equivalence checking, and minimal e-class diff localization so sibling
//! `OnixResearch` labs can consume one canonical pure-Rust Egglog core.

use std::collections::BTreeSet;

// Re-export canonical zero-dependency Datalog & E-Graph primitives for direct library reuse.
pub use crate::datalog::{
    Atom, Database, EvalStats, Literal, Program, Rule, StratificationError, Term,
};
pub use crate::egraph::{
    CostModel, EClass, EGraph, ENode, Id, Pat, RecExpr, RewriteRule, SaturationStats, UnionFind,
};

/// Ergonomic wrapper bundling a stratified Datalog `Program` and `Database`.
#[derive(Debug, Clone, Default)]
pub struct DatalogEngine {
    program: Program,
    db: Database,
}

impl DatalogEngine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_program(program: Program) -> Self {
        Self {
            program,
            db: Database::new(),
        }
    }

    pub fn add_fact(&mut self, pred: &str, tuple: &[&str]) -> bool {
        self.db.insert_strs(pred, tuple)
    }

    pub fn add_owned_fact(&mut self, pred: &str, tuple: Vec<String>) -> bool {
        self.db.insert(pred, tuple)
    }

    pub fn add_rule(&mut self, rule: Rule) {
        self.program.add_rule(rule);
    }

    pub fn add_program(&mut self, program: Program) {
        for rule in program.rules {
            self.program.add_rule(rule);
        }
    }

    /// Evaluate the stratified Datalog program to fixed point using semi-naive iteration.
    pub fn eval(&mut self) -> Result<EvalStats, StratificationError> {
        self.program.eval_semi_naive(&mut self.db)
    }

    pub fn database(&self) -> &Database {
        &self.db
    }

    pub fn database_mut(&mut self) -> &mut Database {
        &mut self.db
    }

    pub fn program(&self) -> &Program {
        &self.program
    }

    pub fn relation_vec(&self, pred: &str) -> Vec<Vec<String>> {
        self.db.relation_vec(pred)
    }

    pub fn relation_count(&self, pred: &str) -> usize {
        self.db.relation_count(pred)
    }

    /// Project a column of a derived Datalog relation into Egglog `required_facts` guard tokens.
    pub fn derive_guard_tokens(
        &self,
        pred: &str,
        col_idx: usize,
        prefix: &str,
    ) -> BTreeSet<String> {
        let mut tokens = BTreeSet::new();
        if let Some(tuples) = self.db.relation(pred) {
            for tuple in tuples {
                if let Some(val) = tuple.get(col_idx) {
                    tokens.insert(format!("{prefix}{val}"));
                }
            }
        }
        tokens
    }

    /// Export EDB + IDB rules in deterministic Souffle-compatible `.dl` syntax.
    pub fn export_dl(&self) -> String {
        self.program.export_dl(&self.db)
    }
}

/// Deterministic saturation bounds for congruence-closure equality saturation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SaturationConfig {
    pub max_iters: usize,
    pub max_nodes: usize,
}

impl Default for SaturationConfig {
    fn default() -> Self {
        Self {
            max_iters: 16,
            max_nodes: 4096,
        }
    }
}

impl SaturationConfig {
    pub fn new(max_iters: usize, max_nodes: usize) -> Self {
        Self {
            max_iters,
            max_nodes,
        }
    }
}

/// A minimal localized structural divergence between two non-equivalent e-classes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprMismatch {
    pub path: String,
    pub lhs_sexpr: String,
    pub rhs_sexpr: String,
}

/// Deterministic structural & e-class comparison summary between two e-classes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EClassDiff {
    pub equivalent: bool,
    pub lhs_class: Id,
    pub rhs_class: Id,
    pub lhs_best: Option<RecExpr>,
    pub rhs_best: Option<RecExpr>,
    pub shared_ops: BTreeSet<String>,
    pub lhs_only_ops: BTreeSet<String>,
    pub rhs_only_ops: BTreeSet<String>,
    pub minimal_mismatches: Vec<ExprMismatch>,
}

/// Result of attempting to prove two `RecExpr` terms equivalent via Egglog saturation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquivalenceProof {
    pub equivalent: bool,
    pub lhs_id: Id,
    pub rhs_id: Id,
    pub stats: SaturationStats,
    pub diff: EClassDiff,
}

/// Compute a deterministic minimal diff between two e-classes in an `EGraph`.
///
/// - When `lhs` and `rhs` belong to the same canonical e-class, returns `equivalent = true`
///   with an empty `minimal_mismatches` vector.
/// - When `lhs` and `rhs` remain distinct, extracts minimal-cost canonical terms for both
///   e-classes, compares their e-class operator vocabularies, and descends structurally while
///   pruning any aligned sub-expressions whose e-classes have already unified.
pub fn diff_eclasses(egraph: &EGraph, cost_model: &CostModel, lhs: Id, rhs: Id) -> EClassDiff {
    let lhs_class = egraph.find(lhs);
    let rhs_class = egraph.find(rhs);
    let lhs_best = egraph.extract_best(cost_model, lhs_class).map(|(_, e)| e);
    let rhs_best = egraph.extract_best(cost_model, rhs_class).map(|(_, e)| e);

    let lhs_ops = collect_class_ops(egraph, lhs_class);
    let rhs_ops = collect_class_ops(egraph, rhs_class);
    let shared_ops: BTreeSet<String> = lhs_ops.intersection(&rhs_ops).cloned().collect();
    let lhs_only_ops: BTreeSet<String> = lhs_ops.difference(&rhs_ops).cloned().collect();
    let rhs_only_ops: BTreeSet<String> = rhs_ops.difference(&lhs_ops).cloned().collect();

    if lhs_class == rhs_class {
        return EClassDiff {
            equivalent: true,
            lhs_class,
            rhs_class,
            lhs_best,
            rhs_best,
            shared_ops,
            lhs_only_ops,
            rhs_only_ops,
            minimal_mismatches: Vec::new(),
        };
    }

    let mut minimal_mismatches = Vec::new();
    if let (Some(l_expr), Some(r_expr)) = (&lhs_best, &rhs_best) {
        collect_minimal_mismatches(egraph, "root", l_expr, r_expr, &mut minimal_mismatches);
    }

    EClassDiff {
        equivalent: false,
        lhs_class,
        rhs_class,
        lhs_best,
        rhs_best,
        shared_ops,
        lhs_only_ops,
        rhs_only_ops,
        minimal_mismatches,
    }
}

fn collect_class_ops(egraph: &EGraph, cid: Id) -> BTreeSet<String> {
    egraph
        .class_nodes(cid)
        .map(|nodes| nodes.iter().map(|n| n.op.clone()).collect())
        .unwrap_or_default()
}

fn collect_minimal_mismatches(
    egraph: &EGraph,
    path: &str,
    lhs: &RecExpr,
    rhs: &RecExpr,
    out: &mut Vec<ExprMismatch>,
) {
    if lhs == rhs {
        return;
    }
    // Prune any sub-expression pair whose e-classes already unified inside the E-Graph.
    if let (Some(l_id), Some(r_id)) = (egraph.lookup_expr(lhs), egraph.lookup_expr(rhs)) {
        if egraph.are_equivalent(l_id, r_id) {
            return;
        }
    }

    match (lhs, rhs) {
        (RecExpr::App(op_l, args_l), RecExpr::App(op_r, args_r))
            if op_l == op_r && args_l.len() == args_r.len() =>
        {
            for (idx, (al, ar)) in args_l.iter().zip(args_r.iter()).enumerate() {
                let child_path = format!("{path}.{op_l}[{idx}]");
                collect_minimal_mismatches(egraph, &child_path, al, ar, out);
            }
        }
        _ => {
            out.push(ExprMismatch {
                path: path.to_string(),
                lhs_sexpr: lhs.to_sexpr(),
                rhs_sexpr: rhs.to_sexpr(),
            });
        }
    }
}

/// Unified pure-Rust Egglog session combining `DatalogEngine`, congruence-closure `EGraph`
/// equality saturation, cost extraction, equivalence proving, and minimal e-class diffing.
#[derive(Debug, Clone)]
pub struct EgglogSession {
    egraph: EGraph,
    datalog: DatalogEngine,
    rules: Vec<RewriteRule>,
    guard_facts: BTreeSet<String>,
    cost_model: CostModel,
}

impl Default for EgglogSession {
    fn default() -> Self {
        Self::new()
    }
}

impl EgglogSession {
    pub fn new() -> Self {
        Self {
            egraph: EGraph::new(),
            datalog: DatalogEngine::new(),
            rules: Vec::new(),
            guard_facts: BTreeSet::new(),
            cost_model: CostModel::default(),
        }
    }

    pub fn with_cost_model(cost_model: CostModel) -> Self {
        Self {
            cost_model,
            ..Self::new()
        }
    }

    pub fn egraph(&self) -> &EGraph {
        &self.egraph
    }

    pub fn egraph_mut(&mut self) -> &mut EGraph {
        &mut self.egraph
    }

    pub fn datalog(&self) -> &DatalogEngine {
        &self.datalog
    }

    pub fn datalog_mut(&mut self) -> &mut DatalogEngine {
        &mut self.datalog
    }

    pub fn cost_model(&self) -> &CostModel {
        &self.cost_model
    }

    pub fn cost_model_mut(&mut self) -> &mut CostModel {
        &mut self.cost_model
    }

    pub fn add_expr(&mut self, expr: &RecExpr) -> Id {
        self.egraph.add_expr(expr)
    }

    pub fn add_node(&mut self, node: ENode) -> Id {
        self.egraph.add(node)
    }

    pub fn union(&mut self, a: Id, b: Id) -> bool {
        self.egraph.union(a, b)
    }

    pub fn rebuild(&mut self) {
        self.egraph.rebuild();
    }

    pub fn find(&self, id: Id) -> Id {
        self.egraph.find(id)
    }

    pub fn are_equivalent(&self, a: Id, b: Id) -> bool {
        self.egraph.are_equivalent(a, b)
    }

    pub fn add_rewrite(&mut self, rule: RewriteRule) {
        self.rules.push(rule);
    }

    pub fn add_rewrites(&mut self, rules: impl IntoIterator<Item = RewriteRule>) {
        self.rules.extend(rules);
    }

    pub fn add_guard_fact(&mut self, token: impl Into<String>) {
        self.guard_facts.insert(token.into());
    }

    pub fn add_guard_facts(&mut self, tokens: impl IntoIterator<Item = String>) {
        self.guard_facts.extend(tokens);
    }

    pub fn guard_facts(&self) -> &BTreeSet<String> {
        &self.guard_facts
    }

    /// Run bounded congruence-closure equality saturation using the session's active guard facts.
    pub fn saturate(&mut self, cfg: SaturationConfig) -> SaturationStats {
        self.egraph
            .saturate(&self.rules, &self.guard_facts, cfg.max_iters, cfg.max_nodes)
    }

    /// Evaluate the embedded `DatalogEngine` to fixpoint, project derived relation columns into
    /// Egglog guard tokens (`(relation, col_idx, prefix)`), and run congruence-closure saturation.
    pub fn saturate_with_datalog(
        &mut self,
        cfg: SaturationConfig,
        guard_bindings: &[(&str, usize, &str)],
    ) -> Result<(EvalStats, SaturationStats), StratificationError> {
        let dl_stats = self.datalog.eval()?;
        for &(pred, col_idx, prefix) in guard_bindings {
            let derived = self.datalog.derive_guard_tokens(pred, col_idx, prefix);
            self.guard_facts.extend(derived);
        }
        let sat_stats = self.saturate(cfg);
        Ok((dl_stats, sat_stats))
    }

    /// Extract the minimal-cost canonical expression for `root` using the session's `CostModel`.
    pub fn extract_best(&self, root: Id) -> Option<(u64, RecExpr)> {
        self.egraph.extract_best(&self.cost_model, root)
    }

    /// Extract the minimal-cost canonical expression for `root` using a custom `CostModel`.
    pub fn extract_best_with_cost(
        &self,
        cost_model: &CostModel,
        root: Id,
    ) -> Option<(u64, RecExpr)> {
        self.egraph.extract_best(cost_model, root)
    }

    /// Compute a minimal e-class diff between `lhs` and `rhs` in the current saturated e-graph.
    pub fn diff_classes(&self, lhs: Id, rhs: Id) -> EClassDiff {
        diff_eclasses(&self.egraph, &self.cost_model, lhs, rhs)
    }

    /// Insert `lhs` and `rhs`, saturate under congruence closure, check equivalence,
    /// and compute a minimal e-class diff for diagnostics or counterexample localization.
    pub fn prove_equivalent(
        &mut self,
        lhs: &RecExpr,
        rhs: &RecExpr,
        cfg: SaturationConfig,
    ) -> EquivalenceProof {
        let lhs_id = self.add_expr(lhs);
        let rhs_id = self.add_expr(rhs);
        let stats = self.saturate(cfg);
        let diff = self.diff_classes(lhs_id, rhs_id);
        let equivalent = diff.equivalent;
        EquivalenceProof {
            equivalent,
            lhs_id: self.find(lhs_id),
            rhs_id: self.find(rhs_id),
            stats,
            diff,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arithmetic_rewrites() -> Vec<RewriteRule> {
        let v = Pat::var;
        let l = Pat::leaf;
        let a = Pat::app;
        vec![
            RewriteRule {
                name: "add-comm".to_string(),
                lhs: a("add", vec![v("x"), v("y")]),
                rhs: a("add", vec![v("y"), v("x")]),
                required_facts: vec![],
                rationale: "Addition commutativity".to_string(),
            },
            RewriteRule {
                name: "mul-two-to-shl".to_string(),
                lhs: a("mul", vec![v("x"), l("2")]),
                rhs: a("shl", vec![v("x"), l("1")]),
                required_facts: vec!["sound:bitshift".to_string()],
                rationale: "Datalog-guarded strength reduction".to_string(),
            },
            RewriteRule {
                name: "add-self-to-mul-two".to_string(),
                lhs: a("add", vec![v("x"), v("x")]),
                rhs: a("mul", vec![v("x"), l("2")]),
                required_facts: vec![],
                rationale: "Fold x + x -> x * 2".to_string(),
            },
        ]
    }

    #[test]
    fn datalog_guarded_egglog_session_proves_equivalence_and_extracts_cheapest() {
        let mut cost = CostModel::with_default_cost(10);
        cost.set_op_cost("mul", 30)
            .set_op_cost("add", 12)
            .set_op_cost("shl", 4)
            .set_op_cost("x", 1)
            .set_op_cost("1", 1)
            .set_op_cost("2", 1);

        let mut session = EgglogSession::with_cost_model(cost);
        session.add_rewrites(arithmetic_rewrites());

        // Derive soundness guard via stratified Datalog!
        session.datalog_mut().add_fact("safe_op", &["bitshift"]);
        session.datalog_mut().add_rule(Rule::new(
            Atom::new("verified_sound", vec![Term::var("Op")]),
            vec![
                Literal::Positive(Atom::new("safe_op", vec![Term::var("Op")])),
                Literal::Negative(Atom::new("unsafe_op", vec![Term::var("Op")])),
            ],
        ));

        let lhs = RecExpr::app("add", vec![RecExpr::atom("x"), RecExpr::atom("x")]);
        let rhs = RecExpr::app("shl", vec![RecExpr::atom("x"), RecExpr::atom("1")]);
        let lid = session.add_expr(&lhs);
        let rid = session.add_expr(&rhs);

        let (dl_stats, sat_stats) = session
            .saturate_with_datalog(
                SaturationConfig::new(8, 512),
                &[("verified_sound", 0, "sound:")],
            )
            .expect("stratified Datalog eval succeeds");

        assert!(dl_stats.idb_facts_derived >= 1);
        assert!(sat_stats.saturated_cleanly);
        assert!(session.are_equivalent(lid, rid));

        let diff = session.diff_classes(lid, rid);
        assert!(diff.equivalent);
        assert!(diff.minimal_mismatches.is_empty());

        let (best_cost, best_expr) = session.extract_best(lid).expect("extracts best");
        assert_eq!(best_expr.to_sexpr(), "(shl x 1)");
        assert_eq!(best_cost, 6);
    }

    #[test]
    fn minimal_eclass_diff_prunes_equivalent_subtrees_and_localizes_divergence() {
        let mut cost = CostModel::with_default_cost(5);
        cost.set_op_cost("add", 6)
            .set_op_cost("mul", 8)
            .set_op_cost("sub", 8);

        let mut session = EgglogSession::with_cost_model(cost);
        session.add_rewrites(arithmetic_rewrites());

        // Left arg `(add a b)` vs `(add b a)` WILL unify via add-comm;
        // right arg `(mul c 3)` vs `(sub c 3)` remains genuinely distinct!
        let lhs = RecExpr::app(
            "pair",
            vec![
                RecExpr::app("add", vec![RecExpr::atom("a"), RecExpr::atom("b")]),
                RecExpr::app("mul", vec![RecExpr::atom("c"), RecExpr::atom("3")]),
            ],
        );
        let rhs = RecExpr::app(
            "pair",
            vec![
                RecExpr::app("add", vec![RecExpr::atom("b"), RecExpr::atom("a")]),
                RecExpr::app("sub", vec![RecExpr::atom("c"), RecExpr::atom("3")]),
            ],
        );

        let proof = session.prove_equivalent(&lhs, &rhs, SaturationConfig::new(8, 512));
        assert!(!proof.equivalent);
        assert_eq!(proof.diff.minimal_mismatches.len(), 1);
        let mm = &proof.diff.minimal_mismatches[0];
        assert_eq!(mm.path, "root.pair[1]");
        assert_eq!(mm.lhs_sexpr, "(mul c 3)");
        assert_eq!(mm.rhs_sexpr, "(sub c 3)");
    }
}
