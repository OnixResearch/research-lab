//! Pure-Rust Semi-Naive Datalog Fixed-Point Engine with Stratified Negation.
//!
//! Zero external dependencies, `#![forbid(unsafe_code)]`, deterministic `BTreeMap`/`BTreeSet`
//! evaluation, Tarjan SCC stratification check (rejecting negative recursion cycles),
//! semi-naive delta-relation fixpoint iteration, and Souffle-compatible `.dl` export.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Term {
    Var(String),
    Const(String),
}

impl Term {
    pub fn var(name: &str) -> Self {
        Term::Var(name.to_string())
    }

    pub fn constant(val: &str) -> Self {
        Term::Const(val.to_string())
    }

    pub fn is_wildcard(&self) -> bool {
        matches!(self, Term::Var(v) if v == "_")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Atom {
    pub pred: String,
    pub args: Vec<Term>,
}

impl Atom {
    pub fn new(pred: &str, args: Vec<Term>) -> Self {
        Self {
            pred: pred.to_string(),
            args,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Literal {
    Positive(Atom),
    Negative(Atom),
    NotEqual(Term, Term),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub head: Atom,
    pub body: Vec<Literal>,
}

impl Rule {
    pub fn new(head: Atom, body: Vec<Literal>) -> Self {
        Self { head, body }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StratificationError {
    NegativeCycle { from_pred: String, to_pred: String },
    UnboundHeadVariable { rule_head: String, variable: String },
}

impl fmt::Display for StratificationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StratificationError::NegativeCycle { from_pred, to_pred } => write!(
                f,
                "unstratifiable negative recursion cycle involving `{from_pred}` -> `{to_pred}`"
            ),
            StratificationError::UnboundHeadVariable {
                rule_head,
                variable,
            } => write!(
                f,
                "unsafe Datalog rule `{rule_head}`: head variable `{variable}` is not bound by any positive body literal"
            ),
        }
    }
}

impl std::error::Error for StratificationError {}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Database {
    relations: BTreeMap<String, BTreeSet<Vec<String>>>,
}

impl Database {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, pred: &str, tuple: Vec<String>) -> bool {
        self.relations
            .entry(pred.to_string())
            .or_default()
            .insert(tuple)
    }

    pub fn insert_strs(&mut self, pred: &str, tuple: &[&str]) -> bool {
        self.insert(pred, tuple.iter().map(|s| (*s).to_string()).collect())
    }

    pub fn relation(&self, pred: &str) -> Option<&BTreeSet<Vec<String>>> {
        self.relations.get(pred)
    }

    pub fn relation_vec(&self, pred: &str) -> Vec<Vec<String>> {
        self.relations
            .get(pred)
            .map(|set| set.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn relation_count(&self, pred: &str) -> usize {
        self.relations.get(pred).map_or(0, BTreeSet::len)
    }

    pub fn total_facts(&self) -> usize {
        self.relations.values().map(BTreeSet::len).sum()
    }

    pub fn relations(&self) -> &BTreeMap<String, BTreeSet<Vec<String>>> {
        &self.relations
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvalStats {
    pub strata_count: usize,
    pub total_iterations: usize,
    pub rule_firings: usize,
    pub edb_facts: usize,
    pub idb_facts_derived: usize,
    pub total_facts: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Program {
    pub rules: Vec<Rule>,
}

impl Program {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_rule(&mut self, rule: Rule) {
        self.rules.push(rule);
    }

    /// Compute stratification layers using Tarjan SCC + DAG longest-path strata.
    pub fn stratify(&self) -> Result<Vec<Vec<usize>>, StratificationError> {
        // Range-restriction check: every non-wildcard head variable must appear in a positive literal.
        for rule in &self.rules {
            let mut pos_vars = BTreeSet::new();
            for lit in &rule.body {
                if let Literal::Positive(atom) = lit {
                    for arg in &atom.args {
                        if let Term::Var(v) = arg {
                            if v != "_" {
                                pos_vars.insert(v.clone());
                            }
                        }
                    }
                }
            }
            for arg in &rule.head.args {
                if let Term::Var(v) = arg {
                    if !pos_vars.contains(v) {
                        return Err(StratificationError::UnboundHeadVariable {
                            rule_head: rule.head.pred.clone(),
                            variable: v.clone(),
                        });
                    }
                }
            }
        }

        // Collect all predicates and directed edges (body_pred -> head_pred, is_neg).
        let mut preds = BTreeSet::new();
        let mut edges: BTreeMap<String, Vec<(String, bool)>> = BTreeMap::new();
        for rule in &self.rules {
            preds.insert(rule.head.pred.clone());
            for lit in &rule.body {
                match lit {
                    Literal::Positive(a) => {
                        preds.insert(a.pred.clone());
                        edges
                            .entry(a.pred.clone())
                            .or_default()
                            .push((rule.head.pred.clone(), false));
                    }
                    Literal::Negative(a) => {
                        preds.insert(a.pred.clone());
                        edges
                            .entry(a.pred.clone())
                            .or_default()
                            .push((rule.head.pred.clone(), true));
                    }
                    Literal::NotEqual(_, _) => {}
                }
            }
        }

        // Tarjan's SCC algorithm (deterministic BTree order).
        let pred_list: Vec<String> = preds.into_iter().collect();
        let pred_idx: BTreeMap<String, usize> = pred_list
            .iter()
            .enumerate()
            .map(|(i, p)| (p.clone(), i))
            .collect();

        let n = pred_list.len();
        let mut adj: Vec<Vec<(usize, bool)>> = vec![Vec::new(); n];
        for (u_name, outs) in &edges {
            let u = pred_idx[u_name];
            for (v_name, is_neg) in outs {
                adj[u].push((pred_idx[v_name], *is_neg));
            }
        }

        struct Tarjan {
            index: usize,
            indices: Vec<Option<usize>>,
            lowlink: Vec<usize>,
            on_stack: Vec<bool>,
            stack: Vec<usize>,
            sccs: Vec<Vec<usize>>,
            scc_of: Vec<usize>,
        }

        impl Tarjan {
            fn dfs(&mut self, v: usize, adj: &[Vec<(usize, bool)>]) {
                self.indices[v] = Some(self.index);
                self.lowlink[v] = self.index;
                self.index += 1;
                self.stack.push(v);
                self.on_stack[v] = true;

                for &(w, _) in &adj[v] {
                    if self.indices[w].is_none() {
                        self.dfs(w, adj);
                        self.lowlink[v] = self.lowlink[v].min(self.lowlink[w]);
                    } else if self.on_stack[w] {
                        self.lowlink[v] = self.lowlink[v].min(self.indices[w].unwrap());
                    }
                }

                if self.lowlink[v] == self.indices[v].unwrap() {
                    let scc_id = self.sccs.len();
                    let mut comp = Vec::new();
                    while let Some(w) = self.stack.pop() {
                        self.on_stack[w] = false;
                        self.scc_of[w] = scc_id;
                        comp.push(w);
                        if w == v {
                            break;
                        }
                    }
                    self.sccs.push(comp);
                }
            }
        }

        let mut tarjan = Tarjan {
            index: 0,
            indices: vec![None; n],
            lowlink: vec![0; n],
            on_stack: vec![false; n],
            stack: Vec::new(),
            sccs: Vec::new(),
            scc_of: vec![0; n],
        };

        for v in 0..n {
            if tarjan.indices[v].is_none() {
                tarjan.dfs(v, &adj);
            }
        }

        // Check for negative edges inside any SCC.
        let num_sccs = tarjan.sccs.len();
        let mut scc_edges: Vec<Vec<(usize, bool)>> = vec![Vec::new(); num_sccs];
        for (u, outs) in adj.iter().enumerate() {
            let su = tarjan.scc_of[u];
            for &(v, is_neg) in outs {
                let sv = tarjan.scc_of[v];
                if su == sv {
                    if is_neg {
                        return Err(StratificationError::NegativeCycle {
                            from_pred: pred_list[u].clone(),
                            to_pred: pred_list[v].clone(),
                        });
                    }
                } else {
                    scc_edges[su].push((sv, is_neg));
                }
            }
        }

        // Bellman-Ford style longest path on SCC DAG to compute minimal stratum numbers.
        // Guaranteed finite because SCC graph is a DAG.
        let mut scc_stratum = vec![0usize; num_sccs];
        for _ in 0..num_sccs {
            let mut changed = false;
            for (su, outs) in scc_edges.iter().enumerate() {
                for &(sv, is_neg) in outs {
                    let req = scc_stratum[su] + usize::from(is_neg);
                    if req > scc_stratum[sv] {
                        scc_stratum[sv] = req;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }

        let max_stratum = scc_stratum.iter().copied().max().unwrap_or(0);
        let mut strata_rules: Vec<Vec<usize>> = vec![Vec::new(); max_stratum + 1];
        for (rule_idx, rule) in self.rules.iter().enumerate() {
            let p_idx = pred_idx[&rule.head.pred];
            let st = scc_stratum[tarjan.scc_of[p_idx]];
            strata_rules[st].push(rule_idx);
        }

        // Drop empty trailing strata if any.
        let non_empty: Vec<Vec<usize>> =
            strata_rules.into_iter().filter(|r| !r.is_empty()).collect();
        Ok(non_empty)
    }

    /// Evaluate the program to fixed point using stratified **semi-naive** delta iteration.
    pub fn eval_semi_naive(&self, db: &mut Database) -> Result<EvalStats, StratificationError> {
        let strata = self.stratify()?;
        let edb_facts = db.total_facts();
        let mut total_iterations = 0usize;
        let mut rule_firings = 0usize;

        for stratum_rule_indices in &strata {
            // Iteration 0: full evaluation of stratum rules to seed delta.
            let mut delta: BTreeMap<String, BTreeSet<Vec<String>>> = BTreeMap::new();
            total_iterations += 1;
            for &r_idx in stratum_rule_indices {
                let rule = &self.rules[r_idx];
                rule_firings += 1;
                let derived = eval_rule_full(rule, db);
                for tuple in derived {
                    let exists = db
                        .relation(&rule.head.pred)
                        .is_some_and(|rel| rel.contains(&tuple));
                    if !exists {
                        delta
                            .entry(rule.head.pred.clone())
                            .or_default()
                            .insert(tuple);
                    }
                }
            }
            for (pred, tuples) in &delta {
                for tuple in tuples {
                    db.insert(pred, tuple.clone());
                }
            }

            // Semi-naive delta loop until fixpoint.
            while delta.values().any(|s| !s.is_empty()) {
                total_iterations += 1;
                let mut next_delta: BTreeMap<String, BTreeSet<Vec<String>>> = BTreeMap::new();

                for &r_idx in stratum_rule_indices {
                    let rule = &self.rules[r_idx];
                    let pos_indices: Vec<usize> = rule
                        .body
                        .iter()
                        .enumerate()
                        .filter_map(|(i, lit)| match lit {
                            Literal::Positive(a)
                                if delta.get(&a.pred).is_some_and(|s| !s.is_empty()) =>
                            {
                                Some(i)
                            }
                            _ => None,
                        })
                        .collect();

                    for delta_pos_idx in pos_indices {
                        rule_firings += 1;
                        let derived = eval_rule_with_delta(rule, db, &delta, delta_pos_idx);
                        for tuple in derived {
                            let exists = db
                                .relation(&rule.head.pred)
                                .is_some_and(|rel| rel.contains(&tuple));
                            if !exists {
                                next_delta
                                    .entry(rule.head.pred.clone())
                                    .or_default()
                                    .insert(tuple);
                            }
                        }
                    }
                }

                for (pred, tuples) in &next_delta {
                    for tuple in tuples {
                        db.insert(pred, tuple.clone());
                    }
                }
                delta = next_delta;
            }
        }

        let total_facts = db.total_facts();
        Ok(EvalStats {
            strata_count: strata.len(),
            total_iterations,
            rule_firings,
            edb_facts,
            idb_facts_derived: total_facts.saturating_sub(edb_facts),
            total_facts,
        })
    }

    /// Reference stratified naive evaluator (used to verify exact semi-naive parity in tests).
    pub fn eval_naive(&self, db: &mut Database) -> Result<EvalStats, StratificationError> {
        let strata = self.stratify()?;
        let edb_facts = db.total_facts();
        let mut total_iterations = 0usize;
        let mut rule_firings = 0usize;

        for stratum_rule_indices in &strata {
            loop {
                total_iterations += 1;
                let mut newly_added = Vec::new();
                for &r_idx in stratum_rule_indices {
                    let rule = &self.rules[r_idx];
                    rule_firings += 1;
                    for tuple in eval_rule_full(rule, db) {
                        let exists = db
                            .relation(&rule.head.pred)
                            .is_some_and(|rel| rel.contains(&tuple));
                        if !exists {
                            newly_added.push((rule.head.pred.clone(), tuple));
                        }
                    }
                }
                if newly_added.is_empty() {
                    break;
                }
                for (pred, tuple) in newly_added {
                    db.insert(&pred, tuple);
                }
            }
        }

        let total_facts = db.total_facts();
        Ok(EvalStats {
            strata_count: strata.len(),
            total_iterations,
            rule_firings,
            edb_facts,
            idb_facts_derived: total_facts.saturating_sub(edb_facts),
            total_facts,
        })
    }

    /// Export EDB facts and stratified IDB rules in standard Souffle-compatible `.dl` format.
    pub fn export_dl(&self, edb: &Database) -> String {
        let mut out = String::new();
        out.push_str(
            "// Generated deterministically by OnixResearch/research-lab (vault-reconciler-v1)\n",
        );
        out.push_str("// Semi-naive stratified Datalog program and extensional database (EDB)\n\n");

        // Collect predicate arities.
        let mut arities: BTreeMap<String, usize> = BTreeMap::new();
        for (pred, tuples) in edb.relations() {
            if let Some(first) = tuples.iter().next() {
                arities.insert(pred.clone(), first.len());
            }
        }
        for rule in &self.rules {
            arities.insert(rule.head.pred.clone(), rule.head.args.len());
            for lit in &rule.body {
                match lit {
                    Literal::Positive(a) | Literal::Negative(a) => {
                        arities.insert(a.pred.clone(), a.args.len());
                    }
                    Literal::NotEqual(_, _) => {}
                }
            }
        }

        for (pred, arity) in &arities {
            out.push_str(&format!(".decl {pred}("));
            for i in 0..*arity {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(&format!("a{i}: symbol"));
            }
            out.push_str(")\n");
        }
        out.push('\n');

        let mut idb_heads: BTreeSet<&str> = BTreeSet::new();
        for rule in &self.rules {
            idb_heads.insert(rule.head.pred.as_str());
        }
        for head in idb_heads {
            out.push_str(&format!(".output {head}\n"));
        }
        out.push('\n');

        out.push_str("// === Rules (IDB) ===\n");
        for rule in &self.rules {
            out.push_str(&format_atom(&rule.head));
            out.push_str(" :-\n    ");
            for (idx, lit) in rule.body.iter().enumerate() {
                if idx > 0 {
                    out.push_str(",\n    ");
                }
                match lit {
                    Literal::Positive(a) => out.push_str(&format_atom(a)),
                    Literal::Negative(a) => {
                        out.push('!');
                        out.push_str(&format_atom(a));
                    }
                    Literal::NotEqual(lhs, rhs) => {
                        out.push_str(&format!("{} != {}", format_term(lhs), format_term(rhs)));
                    }
                }
            }
            out.push_str(".\n\n");
        }

        out.push_str("// === Facts (EDB) ===\n");
        for (pred, tuples) in edb.relations() {
            for tuple in tuples {
                out.push_str(pred);
                out.push('(');
                for (i, val) in tuple.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    out.push_str(&quote_dl(val));
                }
                out.push_str(").\n");
            }
        }
        out
    }
}

fn format_term(t: &Term) -> String {
    match t {
        Term::Var(v) => v.clone(),
        Term::Const(c) => quote_dl(c),
    }
}

fn format_atom(a: &Atom) -> String {
    let args: Vec<String> = a.args.iter().map(format_term).collect();
    format!("{}({})", a.pred, args.join(", "))
}

fn quote_dl(s: &str) -> String {
    let escaped = s
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', " ");
    format!("\"{escaped}\"")
}

type Env = BTreeMap<String, String>;

fn eval_rule_full(rule: &Rule, db: &Database) -> Vec<Vec<String>> {
    let pos_lits: Vec<&Atom> = rule
        .body
        .iter()
        .filter_map(|lit| match lit {
            Literal::Positive(a) => Some(a),
            _ => None,
        })
        .collect();
    let mut envs = vec![Env::new()];
    for atom in pos_lits {
        let Some(rel) = db.relation(&atom.pred) else {
            return Vec::new();
        };
        envs = join_atom(&envs, atom, rel);
        if envs.is_empty() {
            return Vec::new();
        }
    }
    filter_and_project(rule, db, &envs)
}

fn eval_rule_with_delta(
    rule: &Rule,
    db: &Database,
    delta: &BTreeMap<String, BTreeSet<Vec<String>>>,
    delta_body_idx: usize,
) -> Vec<Vec<String>> {
    let mut envs = vec![Env::new()];
    // Bind the delta positive literal first for maximum selectivity!
    if let Literal::Positive(delta_atom) = &rule.body[delta_body_idx] {
        let Some(delta_rel) = delta.get(&delta_atom.pred) else {
            return Vec::new();
        };
        envs = join_atom(&envs, delta_atom, delta_rel);
        if envs.is_empty() {
            return Vec::new();
        }
    }

    for (idx, lit) in rule.body.iter().enumerate() {
        if idx == delta_body_idx {
            continue;
        }
        if let Literal::Positive(atom) = lit {
            let Some(rel) = db.relation(&atom.pred) else {
                return Vec::new();
            };
            envs = join_atom(&envs, atom, rel);
            if envs.is_empty() {
                return Vec::new();
            }
        }
    }

    filter_and_project(rule, db, &envs)
}

fn join_atom(envs: &[Env], atom: &Atom, rel: &BTreeSet<Vec<String>>) -> Vec<Env> {
    let mut next = Vec::new();
    for env in envs {
        for tuple in rel {
            if tuple.len() != atom.args.len() {
                continue;
            }
            let mut merged = env.clone();
            let mut ok = true;
            for (term, val) in atom.args.iter().zip(tuple.iter()) {
                match term {
                    Term::Const(c) => {
                        if c != val {
                            ok = false;
                            break;
                        }
                    }
                    Term::Var(v) if v == "_" => {}
                    Term::Var(v) => {
                        if let Some(bound) = merged.get(v) {
                            if bound != val {
                                ok = false;
                                break;
                            }
                        } else {
                            merged.insert(v.clone(), val.clone());
                        }
                    }
                }
            }
            if ok {
                next.push(merged);
            }
        }
    }
    next
}

fn resolve_term<'a>(term: &'a Term, env: &'a Env) -> Option<&'a str> {
    match term {
        Term::Const(c) => Some(c.as_str()),
        Term::Var(v) => env.get(v).map(String::as_str),
    }
}

fn negative_matches(atom: &Atom, env: &Env, db: &Database) -> bool {
    let Some(rel) = db.relation(&atom.pred) else {
        return false;
    };
    'tuples: for tuple in rel {
        if tuple.len() != atom.args.len() {
            continue;
        }
        let mut local = env.clone();
        for (term, val) in atom.args.iter().zip(tuple.iter()) {
            match term {
                Term::Const(c) => {
                    if c != val {
                        continue 'tuples;
                    }
                }
                Term::Var(v) if v == "_" => {}
                Term::Var(v) => {
                    if let Some(bound) = local.get(v) {
                        if bound != val {
                            continue 'tuples;
                        }
                    } else {
                        local.insert(v.clone(), val.clone());
                    }
                }
            }
        }
        return true;
    }
    false
}

fn filter_and_project(rule: &Rule, db: &Database, envs: &[Env]) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    'env_loop: for env in envs {
        for lit in &rule.body {
            match lit {
                Literal::Positive(_) => {}
                Literal::Negative(atom) => {
                    if negative_matches(atom, env, db) {
                        continue 'env_loop;
                    }
                }
                Literal::NotEqual(lhs, rhs) => {
                    let Some(l) = resolve_term(lhs, env) else {
                        continue 'env_loop;
                    };
                    let Some(r) = resolve_term(rhs, env) else {
                        continue 'env_loop;
                    };
                    if l == r {
                        continue 'env_loop;
                    }
                }
            }
        }

        let mut head_tuple = Vec::with_capacity(rule.head.args.len());
        for arg in &rule.head.args {
            if let Some(v) = resolve_term(arg, env) {
                head_tuple.push(v.to_string());
            } else {
                continue 'env_loop;
            }
        }
        out.push(head_tuple);
    }
    out
}

/// Build the canonical `research-lab` cross-vault reconciliation Datalog program.
///
/// Expected EDB relations:
/// - `claim(ClaimId, Lab, Topic, Verdict, Polarity, EvidenceRef)`
/// - `retracted(EntityId)`
/// - `depends_on(ChildId, ParentId)`
/// - `superseded_by(OldId, NewId)`
/// - `failure_mode(FailLab, FailMode, CapTag, FailRef)`
/// - `mechanism(MechLab, Mech, CapTag, EvidenceRef)`
/// - `tested_pair(FailMode, Mech)`
/// - `already_proposed(FailMode, Mech)`
pub fn build_reconciliation_program() -> Program {
    let mut p = Program::new();
    let v = Term::var;
    let c = Term::constant;

    // 1. Transitive dependency closure: depends_on_transitive(X, Y)
    p.add_rule(Rule::new(
        Atom::new("depends_on_transitive", vec![v("X"), v("Y")]),
        vec![Literal::Positive(Atom::new(
            "depends_on",
            vec![v("X"), v("Y")],
        ))],
    ));
    p.add_rule(Rule::new(
        Atom::new("depends_on_transitive", vec![v("X"), v("Z")]),
        vec![
            Literal::Positive(Atom::new("depends_on", vec![v("X"), v("Y")])),
            Literal::Positive(Atom::new("depends_on_transitive", vec![v("Y"), v("Z")])),
        ],
    ));

    // 2. Transitive retraction closure: retracted_transitive(X, Root)
    p.add_rule(Rule::new(
        Atom::new("retracted_transitive", vec![v("X"), v("X")]),
        vec![Literal::Positive(Atom::new("retracted", vec![v("X")]))],
    ));
    p.add_rule(Rule::new(
        Atom::new("retracted_transitive", vec![v("X"), v("Root")]),
        vec![
            Literal::Positive(Atom::new("depends_on", vec![v("X"), v("Y")])),
            Literal::Positive(Atom::new("retracted_transitive", vec![v("Y"), v("Root")])),
        ],
    ));

    // Helper projection for unary negation
    p.add_rule(Rule::new(
        Atom::new("retracted_any", vec![v("X")]),
        vec![Literal::Positive(Atom::new(
            "retracted_transitive",
            vec![v("X"), v("_")],
        ))],
    ));

    // 3. Transitive supersession closure: superseded_transitive(Old, New)
    p.add_rule(Rule::new(
        Atom::new("superseded_transitive", vec![v("Old"), v("New")]),
        vec![Literal::Positive(Atom::new(
            "superseded_by",
            vec![v("Old"), v("New")],
        ))],
    ));
    p.add_rule(Rule::new(
        Atom::new("superseded_transitive", vec![v("Old"), v("Newest")]),
        vec![
            Literal::Positive(Atom::new("superseded_by", vec![v("Old"), v("Mid")])),
            Literal::Positive(Atom::new(
                "superseded_transitive",
                vec![v("Mid"), v("Newest")],
            )),
        ],
    ));

    p.add_rule(Rule::new(
        Atom::new("superseded_any", vec![v("Old")]),
        vec![Literal::Positive(Atom::new(
            "superseded_transitive",
            vec![v("Old"), v("_")],
        ))],
    ));

    // 4. Stratified negation: active_claim excludes transitively retracted & superseded claims.
    p.add_rule(Rule::new(
        Atom::new(
            "active_claim",
            vec![
                v("ClaimId"),
                v("Lab"),
                v("Topic"),
                v("Verdict"),
                v("Polarity"),
                v("Ref"),
            ],
        ),
        vec![
            Literal::Positive(Atom::new(
                "claim",
                vec![
                    v("ClaimId"),
                    v("Lab"),
                    v("Topic"),
                    v("Verdict"),
                    v("Polarity"),
                    v("Ref"),
                ],
            )),
            Literal::Negative(Atom::new("retracted_any", vec![v("ClaimId")])),
            Literal::Negative(Atom::new("superseded_any", vec![v("ClaimId")])),
        ],
    ));

    // 5. Unresolved contradictions among active claims on the same topic with opposite polarity.
    p.add_rule(Rule::new(
        Atom::new(
            "contradiction_pair",
            vec![
                v("Topic"),
                v("ClaimA"),
                v("VerdictA"),
                v("ClaimB"),
                v("VerdictB"),
            ],
        ),
        vec![
            Literal::Positive(Atom::new(
                "active_claim",
                vec![
                    v("ClaimA"),
                    v("_"),
                    v("Topic"),
                    v("VerdictA"),
                    c("positive"),
                    v("_"),
                ],
            )),
            Literal::Positive(Atom::new(
                "active_claim",
                vec![
                    v("ClaimB"),
                    v("_"),
                    v("Topic"),
                    v("VerdictB"),
                    c("negative"),
                    v("_"),
                ],
            )),
            Literal::NotEqual(v("ClaimA"), v("ClaimB")),
        ],
    ));

    // 6. Resolved supersessions (e.g., an older HOLD/BLOCKED claim superseded by a newer verified ADVANCE/PASS).
    p.add_rule(Rule::new(
        Atom::new(
            "resolved_supersession",
            vec![
                v("Topic"),
                v("OldClaim"),
                v("OldVerdict"),
                v("NewClaim"),
                v("NewVerdict"),
            ],
        ),
        vec![
            Literal::Positive(Atom::new(
                "claim",
                vec![
                    v("OldClaim"),
                    v("_"),
                    v("Topic"),
                    v("OldVerdict"),
                    v("_"),
                    v("_"),
                ],
            )),
            Literal::Positive(Atom::new(
                "superseded_transitive",
                vec![v("OldClaim"), v("NewClaim")],
            )),
            Literal::Positive(Atom::new(
                "active_claim",
                vec![
                    v("NewClaim"),
                    v("_"),
                    v("Topic"),
                    v("NewVerdict"),
                    c("positive"),
                    v("_"),
                ],
            )),
        ],
    ));

    // 7. Stale beliefs: claims whose transitive dependency was retracted or superseded while the claim itself wasn't superseded.
    p.add_rule(Rule::new(
        Atom::new(
            "stale_belief",
            vec![v("ClaimId"), v("Lab"), v("Topic"), v("Root"), v("Ref")],
        ),
        vec![
            Literal::Positive(Atom::new(
                "claim",
                vec![v("ClaimId"), v("Lab"), v("Topic"), v("_"), v("_"), v("Ref")],
            )),
            Literal::Positive(Atom::new(
                "depends_on_transitive",
                vec![v("ClaimId"), v("Root")],
            )),
            Literal::Positive(Atom::new("retracted_any", vec![v("Root")])),
            Literal::Negative(Atom::new("superseded_any", vec![v("ClaimId")])),
        ],
    ));
    p.add_rule(Rule::new(
        Atom::new(
            "stale_belief",
            vec![v("ClaimId"), v("Lab"), v("Topic"), v("Root"), v("Ref")],
        ),
        vec![
            Literal::Positive(Atom::new(
                "claim",
                vec![v("ClaimId"), v("Lab"), v("Topic"), v("_"), v("_"), v("Ref")],
            )),
            Literal::Positive(Atom::new(
                "depends_on_transitive",
                vec![v("ClaimId"), v("Root")],
            )),
            Literal::Positive(Atom::new("superseded_any", vec![v("Root")])),
            Literal::Negative(Atom::new("superseded_any", vec![v("ClaimId")])),
        ],
    ));

    // 8. Cross-lab failure bridges: failure_bridge(FailLab, FailMode, MechLab, Mech, EvidenceRef)
    p.add_rule(Rule::new(
        Atom::new(
            "failure_bridge",
            vec![
                v("FailLab"),
                v("FailMode"),
                v("MechLab"),
                v("Mech"),
                v("EvidenceRef"),
            ],
        ),
        vec![
            Literal::Positive(Atom::new(
                "failure_mode",
                vec![v("FailLab"), v("FailMode"), v("CapTag"), v("_")],
            )),
            Literal::Positive(Atom::new(
                "mechanism",
                vec![v("MechLab"), v("Mech"), v("CapTag"), v("EvidenceRef")],
            )),
            Literal::NotEqual(v("FailLab"), v("MechLab")),
            Literal::Negative(Atom::new("retracted_any", vec![v("FailMode")])),
            Literal::Negative(Atom::new("retracted_any", vec![v("Mech")])),
            Literal::Negative(Atom::new("tested_pair", vec![v("FailMode"), v("Mech")])),
        ],
    ));

    // 9. Novel hypotheses: novel_hypothesis(FailLab, FailMode, MechLab, Mech, CapTag, EvidenceRef)
    p.add_rule(Rule::new(
        Atom::new(
            "novel_hypothesis",
            vec![
                v("FailLab"),
                v("FailMode"),
                v("MechLab"),
                v("Mech"),
                v("CapTag"),
                v("EvidenceRef"),
            ],
        ),
        vec![
            Literal::Positive(Atom::new(
                "failure_mode",
                vec![v("FailLab"), v("FailMode"), v("CapTag"), v("_")],
            )),
            Literal::Positive(Atom::new(
                "mechanism",
                vec![v("MechLab"), v("Mech"), v("CapTag"), v("EvidenceRef")],
            )),
            Literal::Positive(Atom::new(
                "failure_bridge",
                vec![
                    v("FailLab"),
                    v("FailMode"),
                    v("MechLab"),
                    v("Mech"),
                    v("EvidenceRef"),
                ],
            )),
            Literal::Negative(Atom::new(
                "already_proposed",
                vec![v("FailMode"), v("Mech")],
            )),
        ],
    ));

    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixpoint_terminates_on_cyclic_dependencies_and_blocks_transitively() {
        let prog = build_reconciliation_program();
        let mut db = Database::new();
        db.insert_strs("retracted", &["claim_a"]);
        db.insert_strs("depends_on", &["claim_b", "claim_a"]);
        db.insert_strs("depends_on", &["claim_c", "claim_b"]);
        db.insert_strs("depends_on", &["claim_b", "claim_c"]); // cycle!
        db.insert_strs(
            "claim",
            &[
                "claim_a",
                "rsi-lab",
                "topic_x",
                "ADVANCE",
                "positive",
                "vault/a.adoc",
            ],
        );
        db.insert_strs(
            "claim",
            &[
                "claim_c",
                "rsi-lab",
                "topic_x",
                "ADVANCE",
                "positive",
                "vault/c.adoc",
            ],
        );
        db.insert_strs(
            "claim",
            &[
                "claim_clean",
                "rsi-lab",
                "topic_y",
                "ADVANCE",
                "positive",
                "vault/clean.adoc",
            ],
        );

        let mut db_naive = db.clone();
        let stats_sn = prog.eval_semi_naive(&mut db).expect("stratified");
        let _stats_naive = prog.eval_naive(&mut db_naive).expect("stratified naive");

        // Exact semi-naive vs naive parity.
        assert_eq!(db, db_naive);
        assert!(stats_sn.strata_count >= 2);

        // Transitive retraction blocks claim_c and flags stale_belief.
        let retr = db.relation("retracted_transitive").unwrap();
        assert!(retr.contains(&vec!["claim_c".to_string(), "claim_a".to_string()]));

        let active = db.relation("active_claim").unwrap();
        assert_eq!(active.len(), 1);
        assert!(active.iter().any(|t| t[0] == "claim_clean"));

        let stale = db.relation("stale_belief").unwrap();
        assert!(stale.iter().any(|t| t[0] == "claim_c" && t[3] == "claim_a"));
    }

    #[test]
    fn contradiction_detection_and_supersession_resolution() {
        let prog = build_reconciliation_program();
        let mut db = Database::new();

        // Topic 1: Active unresolved contradiction (positive vs negative, neither superseded).
        db.insert_strs(
            "claim",
            &[
                "c_pos",
                "rsi-lab",
                "fast_weight_retraction",
                "ADVANCE",
                "positive",
                "rsi-lab/docs/vault/04.adoc",
            ],
        );
        db.insert_strs(
            "claim",
            &[
                "c_neg",
                "memory-lab",
                "fast_weight_retraction",
                "FAIL_COLLATERAL_DAMAGE",
                "negative",
                "memory-lab/evidence/fast-weight-vs-retractable/manifest.json",
            ],
        );

        // Topic 2: Resolved supersession (old HOLD superseded by new PASS).
        db.insert_strs(
            "claim",
            &[
                "c_hold",
                "rsi-lab",
                "bundle_hygiene_f5d0ef27",
                "HOLD_FOR_BUNDLE_HYGIENE",
                "negative",
                "rsi-lab/docs/vault/21.adoc",
            ],
        );
        db.insert_strs(
            "claim",
            &[
                "c_pass",
                "rsi-lab",
                "bundle_hygiene_f5d0ef27",
                "PASS_P1_PACKAGING_HYGIENE_RESOLVED",
                "positive",
                "rsi-lab/docs/vault/22.adoc",
            ],
        );
        db.insert_strs("superseded_by", &["c_hold", "c_pass"]);

        prog.eval_semi_naive(&mut db).expect("stratified");

        let contradictions = db.relation_vec("contradiction_pair");
        assert_eq!(contradictions.len(), 1);
        assert_eq!(contradictions[0][0], "fast_weight_retraction");

        let resolved = db.relation_vec("resolved_supersession");
        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0][0], "bundle_hygiene_f5d0ef27");
        assert_eq!(resolved[0][1], "c_hold");
        assert_eq!(resolved[0][3], "c_pass");
    }

    #[test]
    fn negative_recursion_cycle_is_rejected() {
        let mut p = Program::new();
        p.add_rule(Rule::new(
            Atom::new("bad", vec![Term::var("X")]),
            vec![
                Literal::Positive(Atom::new("seed", vec![Term::var("X")])),
                Literal::Negative(Atom::new("bad", vec![Term::var("X")])),
            ],
        ));
        let err = p.stratify().expect_err("must reject negative cycle");
        assert!(matches!(err, StratificationError::NegativeCycle { .. }));
    }

    #[test]
    fn failure_bridge_respects_cross_lab_and_tested_negation() {
        let prog = build_reconciliation_program();
        let mut db = Database::new();
        db.insert_strs(
            "failure_mode",
            &[
                "rsi-lab",
                "in_place_state_retraction_leak",
                "retractable_state",
                "rsi-lab/docs/vault/04.adoc",
            ],
        );
        db.insert_strs(
            "mechanism",
            &[
                "memory-lab",
                "snapshot_rollback_lineage",
                "retractable_state",
                "memory-lab/evidence/memt-latent-state-comparison/manifest.json",
            ],
        );
        db.insert_strs(
            "mechanism",
            &[
                "memory-lab",
                "already_tried_mech",
                "retractable_state",
                "memory-lab/evidence/old.json",
            ],
        );
        db.insert_strs(
            "tested_pair",
            &["in_place_state_retraction_leak", "already_tried_mech"],
        );

        prog.eval_semi_naive(&mut db).expect("eval");
        let bridges = db.relation_vec("failure_bridge");
        assert_eq!(bridges.len(), 1);
        assert_eq!(bridges[0][3], "snapshot_rollback_lineage");
    }
}
