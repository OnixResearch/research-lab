# Noble Empirical Synthesis (`GPU-HW-41..46`): Direct SSA Codegen + CEGIS, Assurance Tiers, and Total-VRAM Recurrent Economics

- **Date:** 2026-11-30
- **Source Repository:** `OnixResearch/noble-lang` (`main` commits `06847179`, `d44de366`, `49042340`, `f195bcd9`, `9b6a8d76`, `c00d3130`, `802451b2`)
- **Pre-Registered Plans & Receipts:**
  - `verification/gpu-lower/receipts/hw43-crossover-100-receipt.json`
  - `verification/gpu-lower/hw44-preregistered-plan.json` (`sha256: 2bef3cd1474e6776...`)
  - `verification/gpu-lower/receipts/hw44-dominance-receipt.json` (`9b6a8d76`)
  - `verification/gpu-lower/receipts/hw46a-rwkv-scale-receipt.json` (`802451b2`)
  - `verification/gpu-lower/hw46-preregistered-plan.json` (`sha256: 875c9fd20b3bc2d8...`)
- **Independent External Reviews Incorporated:** `underclass/claude-fable-5-2` and `underclass/gpt-6.2-astra` (three rounds: post-HW-43, post-HW-44 strategic theses, and 3-Loop Ouroboros audit).

---

## 1. Headline Empirical Findings

### 1.1 `GPU-HW-44`: Buy Code + Alive2 CEGIS Crushes Buy Flat Weights (`p = 1.03 × 10⁻²⁵`)
Pre-registered `150 tasks × 5 arms = 750 runs` under a **strict equal `120 s` total wall-clock budget** (`total_wall_ms = infer_ms + search_ms + verify_ms` charged to every arm), combining Split A (`crossover-corpus-100.json`, 100 tasks, `94.5%` verbatim op/constant leakage) and Split B (`hw44-heldout-paraphrased-50.json`, 50 tasks across 10 semantic families × 5 tiers, `0.0%` verbatim ops/constants, `0/50` digits):

| Arm | 2 s | 30 s | **120 s (Primary)** | Split A Frozen (100) | Split B Paraphrased (50) | CEGIS Rescued | Spurious Rejected | Median Wall |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `arm4_frontier_codegen_cegis` (`gpt-6.2-astra` direct `noble-ssa/0`) | `0/150` | `38/150` | **`150/150 (100.0%)`** | **`100/100`** | **`50/50`** | `3` | `3` | `38.9 s` |
| `armO_oracle_cegis` *(cheating reference bag-of-symbols)* | `70/150` | `75/150` | `75/150 (50.0%)` | `47/100` | `28/50` | `2` | `10` | `0.14 s` |
| `arm3b_frontier_weights_cegis` (`gpt-6.2-astra` flat weights) | `0/150` | `25/150` | `66/150 (44.0%)` | `37/100` | `29/50` | `2` | `7` | `44.3 s` |
| `armK_keyword_cegis` *(0.01 ms zero-LLM regex prior)* | `60/150` | `60/150` | `62/150 (41.3%)` | **`43/100`** | `19/50` | `0` | `10` | `0.13 s` |
| `arm1_unguided_cegis` *(uniform OE search)* | `35/150` | `42/150` | `42/150 (28.0%)` | `27/100` | `15/50` | `1` | `4` | `0.28 s` |

**Pre-registered verdict:** **`KILL_BUY_WEIGHTS_USE_CODEGEN_CEGIS`**
- **H1 (Buy Code vs. Buy Weights):** `arm4` (`100%`) beat `arm3b` (`44%`) by `+56 pp` (`McNemar p = 1.03 × 10⁻²⁵`) *and* finished faster (`38.9 s` vs `44.3 s`).
- **H2 (Lexical Leakage vs. Real Semantics):** On lexically leaky Split A (`94.5%` verbatim tokens), the `0.01 ms` zero-LLM regex **beat** `gpt-6.2-astra` flat weights (`43/100` vs `37/100`). On `0%`-verbatim Split B, the regex dropped to `19/50` while LLM weights rose to `29/50` (`family_id`-clustered `+20 pp`, 95% CI `[+10 pp, +30 pp]`).
- **H3 (Oracle Unigram Ceiling):** Even a cheating bag-of-symbols oracle (`armO`) saturates at `50%` (`75/150`), proving flat symbol weights hit a hard search-depth wall around 5–6 ops.
- **H4 (Superoptimization vs. Arm 4):** Enumerative arms achieved `0%` SSA op wins and `≤2.67%` `x86_64` instruction wins over `arm4 + LLVM -O3`; `arm4` itself improved on `reference_ssa` in `24/150 (16%)` SSA ops and `5/150 (3.33%)` `znver4` `llvm-mca` RThroughput.
- **Formal Equivalence Is Non-Negotiable:** Across all 5 arms, **34 candidates passed 12/12 native unit tests** and were refuted by Alive2 v21.0 (`spurious_rejected`), with stronger priors increasing false-positive pressure (`4 → 7 → 10`). Alive2 CEGIS repaired 3/3 round-1 failures in `arm4`.
- **Saturation Note:** At `150/150` with only 3 CEGIS rescues, `HW-44` is saturated for frontier models; subsequent benchmarks must include harder `13–20+` op / multi-live-var tasks (`<90%` frontier ceiling).

### 1.2 SSA Core vs. Concatenative & Independent External Signal
- `GPU-HW-41` (`120` live runs across `claude-fable-5-2` + `gpt-6.2-astra`): `60/60` vs `60/60` pass@1 parity, with `noble-ssa/0` **24.0% faster** (`37.6 s` vs `49.5 s`) on 3–5 var multi-use expressions despite `3.86×` more characters.
- Directional external corroboration: Farid Zakaria's `borrIR` (Nov 27–28, 2026) reported Claude Haiku execution-tracing accuracy rising `76%` (mutable Rust) → `86%` (single-assign Rust) → `94%` (LLVM SSA IR), finishing 15% faster in SSA (`174 s` vs `205 s`) despite 3–5× raw file verbosity.
- **Architectural conclusion:** Keep typed, total, UB-free SSA (`noble-ssa/0` / `noble-merkle-ssa/v1`) as the canonical core IR (with `|>` pipe sugar lowered to ordinary def-use edges).

---

## 2. Assurance Taxonomy & Compiler Strategy ("Demote LLVM, Don't Drop It")

Every compiled artifact must carry an explicit, non-blurred assurance tier:

- **Tier A — Formally Verified to Machine Bytes (`.text`):** x86_64 integer kernels proved via Lean 4.35 Binary Translation Validation (`execX86Bytes(ELF.text) = some (evalNobleSsa src)` via `bv_decide`/LRAT) with consumer-reconstructed propositions, independent checker replay, silicon-fuzzed `execX86Bytes`, and proof keys `(source_blake3, text_blake3, semantics_ver, checker_ver)`. LLVM (`opt`, `llc`, `lld`) is treated as an **untrusted performance oracle**.
- **Tier B — Bounded IR Verified:** Alive2 v21.0 IR equivalence plus SSA-level bounds, affine disjointness, and async GPU race-freedom theorems.
- **Tier C — Empirically Validated on Pinned Device/Driver:** NVIDIA PTX / Apple Metal Tensor-Core kernels (PTX passes through closed-source `libnvidia-ptxjitcompiler.so` + driver/firmware before SASS execution, and `mma.sync` rounding order is unspecified; **never** label PTX "formally verified"). Always gate on N-step multi-token drift against a frozen CPU FP32 reference, never step 0 alone and never on the self-optimized artifact itself.

**Role of E-Graphs vs. Interaction Nets:**
- **Verified E-Graphs (`egglog` → Lean 4):** Core mid-end upgrade — every rule proved once in Lean 4 emits linear-size equational proofs (scaling past `bv_decide`'s 64-bit `mul` bit-blasting limit), turns LLM-discovered optimizations into permanent `<1 ms` deterministic passes, and canonicalizes SSA into higher-hit BLAKE3 Merkle classes.
- **Interaction Nets (`inets`):** Defer — pointer-chasing graph reduction is `10×–100×` slower than register/SIMD/Tensor-Core SSA on systems & ML kernels and breaks 1:1 x86_64/LLVM translation validation.

---

## 3. Total-VRAM Recurrent Economics & Hybrid RSI Loop

- **Frozen zero-shot small models prove nothing about trained performance:** `HW-43`'s `2/100` (`0/100` natural `ret`) measured an untrained out-of-distribution `1.5B` RWKV-7, not trained recurrent capability.
- **Total-VRAM Serving Economics (GB10, BF16 weights):**
  - `RWKV7-G1j-7.2B` (`14.4 GiB` weights) holds **constant `33.0 MiB` FP32 state per stream** regardless of context length → **`1,000` resident 16K-token CEGIS agents = `47.4 GiB` total** (fits on one Spark GB10).
  - `Qwen/Qwen3-8B` (`16.4 GiB` weights, 4:1 GQA) requires **`144 KiB/token`** KV-cache → **`1,000` resident 16K-token agents = `2.25 TB` KV-cache** (~28× H100s).
  - **Key scientific test (`GPU-HW-46B`):** Benchmark `RWKV7-{1.5B, 2.9B, 7.2B}` vs. `Qwen3-8B` (LoRA SFT + Alive2 CEGIS on 0%-overlap 300-task DEV corpus `hw46-dev-corpus-300.json`) under **both matched-parameter and matched-total-VRAM (`32–48 GiB`) budgets**, stratifying up to `13–20` ops / `5–8` live variables to test the finite-state recall/copying cliff (`>10 pp` kill criterion).
- **Ordered Roadmap for "Noble Improving Noble":**
  1. **Loop 3-Lite first (Rust-hosted, Tier A x86 integer):** Close one fail-closed promotion loop on a real hot function (e.g., byte lexer behind `build-ffi` or BLAKE3 compress) with Alive2 + Lean 4 `.text` BTV + pinned-hardware timing ratchet + Lean-proved `egglog` rule promotion.
  2. **Loop 1 in parallel (`GPU-HW-46B`):** Establish whether trained `RWKV7-7.2B` clears the pre-registered `verified_solves_per_wall_hour` bar vs. `Qwen3-8B` and multi-step BF16 drift checks.
  3. **Compound across 3 generations on fresh blind single-use lockboxes** beating a matched-volume synthetic-data control; defer full compiler self-hosting beyond targeted `build-ffi` components.
