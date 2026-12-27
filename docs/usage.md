# Command and rule reference

**English** · [简体中文](usage.zh-CN.md)

Build fcheck as described in the [README](../README.md), put the executable on your PATH and run the examples from the repository root.

~~~sh
fcheck --help
fcheck check --help
fcheck --version
fcheck version
fcheck check examples/basic/proof.md
fcheck check examples/basic/proof.md --conditions examples/basic/conditions.md --json
fcheck check - --conditions examples/basic/conditions.md --json < examples/basic/proof.md
~~~

Inputs are UTF-8 and read-only. Run `fcheck check` to find the nearest proof (prefer `proof.fcheck` over `proof.md` in the same directory) in the current directory or its parents. A bare filename such as `draft.md` follows the same search. fcheck looks for the nearest matching `conditions.fcheck` or `conditions.md` starting in the proof’s directory, or the current directory for standard input (`-`). A proof path such as `./proof.md` and any `--conditions FILE` are used exactly as given. The search stops at the filesystem root or the first match, even if that file cannot be read. Exactly one conditions file is allowed. Use a separate file for each input. Standard input replaces the proof when its argument is a single dash.

| Exit | Report | Interpretation |
|---|---|---|
| 0 | VERIFIED | All submitted steps passed under the supplied assumptions. |
| 1 | INVALID_STEP, MISSING_CONDITION, UNSUPPORTED or RESOURCE_LIMIT | The proof could not be established. |
| 2 | PARSE_ERROR or a command-line diagnostic | Correct the input or invocation. |

Read `first_error` for the file, line, label, branch and reason where available. The `steps` array contains accepted steps. Fields `checked` and `remaining` count states checked at a step and still active afterwards. The report gives the peak in `peak_branches` and the final count in `branches`.

## Markdown and ordinary algebra

See the [writing standard](writing-standard.md) for syntax and a complete pair of files. Each display block requires a directive. Place double dollar signs on separate lines. Prose, inline math and fenced code carry no proof authority. A code fence containing `fcheck:` causes a parse error. A proof ending in `SPLIT` fails because expanding states alone checks no conclusion. A final `CASE` verifies only the states specified by `when`, which appears in the JSON step.

- **DECLARE** sets dimensions using M, L, T and Θ. For example, force uses `dim=MLT^-2`. An ordinary variable has unknown dependencies by default. Use `independent`, `const`, `derived` or `func` when justified. A function also requires its argument dimension.
- **NONZERO** establishes a denominator condition. Exact equality can transfer known nonzero status between the two complete sides. **AXIOM** checks syntax, dimensions and denominator conditions while trusting the equality itself.
- **DEFINE** introduces a reserved derived symbol once. All cases must define the same symbol. Verify the meaning of a definition in a separate step.
- **SUBST** matches expression trees on both sides. Use `direction=rl` for reverse substitution, `occurrence=2` for a specific match and `mode=sequential` for ordered replacements. Simultaneous patterns must be distinct and cannot contain one another. Use `using=B_i index=i:1..3` only for explicitly listed labels.
- **ALGEBRA** checks an identity or compares equation residuals up to sign. It checks denominator conditions before exact cross multiplication and treats functions as atoms. Arbitrary rescaling of an equation is unsupported. **ADD** and **SUB** combine at least two sources in the given order.
- **DIFF** uses sum, product, quotient, power and chain rules. Other independent variables and constants have derivative zero. Unknown dependence causes rejection.
- **TRUNCATE** retains polynomial terms below a specified total degree. With `from`, keep the source left side and truncate the right side. Otherwise truncate the submitted left side. DIFF and TRUNCATE cannot serve as exact equations.

## Branch scope and directions

Run `fcheck check examples/piecewise/proof.md` to see [piecewise verification](../examples/piecewise/proof.md). Continuous variables split into negative, zero and positive states. Only the zero state substitutes a numeric value. A single-variable NONZERO removes that state. Each allowed combination must match exactly one row, even when overlapping rows give equal values. Unreachable rows fail.

Binary quantities take values 0 and 1. ORDER constrains a descending chain. An enum of size n takes values 0 through n−1. Authors must justify how these states correspond to physical scenarios. Ordinary equations do not prune the set of states.

SPLIT opens variables explicitly. Sign functions, cases and discrete expressions also open states as needed. CASE checks every active combination matching its `when` tests. Each local statement remains restricted to its scope. MERGE checks the submitted conclusion against exactly one source per state. Use `over=all` or list the variables to release. Released local statements expire. Reusing a global statement can reopen the variables it needs. See the [three-port proof](../examples/multi-port/ports-3/proof.md).

## Symbolic families and local branches

Start conditions with PARAM for arbitrary positive k. Follow the [symbolic example](../examples/symbolic-ports/proof.md) for SUM, AT, CHAIN, allowed index ranges and boundary terms. Keep the k=1 case in view. A potentially empty range cannot justify extracting an endpoint that may be absent.

The [mixed example](../examples/mixed/proof.md) splits `Q,q_i`. The nine combinations describe one arbitrary local item under a global flow state. A local zero condition leaves other items untouched. Only the current index i can carry a local guard. Merge local results with `over=q_i range=1..k` before summing, extracting endpoints or checking a chain. Keep local sign factors inside sums. A global sign may be factored out.

Symbolic mode permits single-letter scalars and arrays, binary and enum states, ORDER and NONZERO on one scalar. Variable denominators, arbitrary bound expressions, piecewise differentiation, continuity and limits are unsupported.

## Resource limits

The parser allows 96 recursive levels and an expression tree depth of 128. Integer literals have at most 4,300 digits. Dimension exponents use signed 64-bit integers. Ordinary ADD and SUB accept at most 128 sources. Each substitution round has a 50,000-node budget and depth limit of 128. A polynomial multiplication permits 50,000 term pairs and degree 256. Each branch expansion allows up to 4,096 states. Exceeding these resource limits returns RESOURCE_LIMIT.

## Plain text and Markdown export

Run `fcheck check examples/plain/proof.fcheck` with the example [conditions](../examples/plain/conditions.fcheck) and [proof](../examples/plain/proof.fcheck). This Lean-inspired format uses the same Rust checker and requires no Lean installation. Write one statement per line using the existing mathematical syntax and rules. Start a comment line with `--`.

~~~text
-- Substitute the pressure drop and isolate the outlet pressure.
Step1 : p-q=2*h := by SUBST from=Balance using=Loss
Step2 : q=p-2*h := by ALGEBRA from=Step1
~~~

After verification succeeds, each `.fcheck` input produces a checkable sibling `.md` file. Files with the generated header are refreshed. Remove the header or save a copy before editing. Unmarked files block export. Failed checks leave previous exports unchanged. Use `--no-export` in CI or read-only directories. JSON lists output paths under `markdown` and reports source line numbers. Standard input uses Markdown.

## Condition audit and offline reports

```sh
fcheck check examples/mixed/proof.md --audit
fcheck check examples/mixed/proof.md --html > report.html
fcheck check proof.fcheck --baseline approved.fcheck --no-export
```

`--audit` shows direct references. Successful checks flag axioms with no explicit references and pairs with identical formula text and range. These observations do not affect acceptance or establish consistency. Declarations and nonzero assumptions may be used implicitly. JSON steps expose direct `references`. Successful reports include `audit.unreferenced_axioms` and `audit.duplicate_axioms`.

`--html` writes a self-contained report to stdout with two-way links and formulas in source form. Redirect to a separate file. This option excludes `--json`. For short ordinary algebra mismatches involving only constants and variables, the diagnostic shows the numerator after subtracting the forward reference residual from the submitted residual and clearing denominators.

`--baseline FILE` compares the conditions byte for byte against a separately stored, reviewed copy. Even a comment or line-ending change stops verification with exit code 2. Protect the baseline independently.

## v0.7 Engineering equations and sign constraints

In ordinary mode, use `SIGN` for sign constraints, `DIV` and `MUL` to divide or multiply both sides by a nonzero factor, and `BOUND` for comparisons. Run `fcheck check examples/resistance/proof.fcheck --no-export` to replay the series flow resistance [conditions](../examples/resistance/conditions.fcheck) and [derivation](../examples/resistance/proof.fcheck).

~~~text
Total : R+S>0 := by BOUND
FlowRate : Q=p/(R+S) := by DIV from=Balance factor=R+S
Forward : Q>0 := by BOUND from=FlowRate
Power : p*Q=p^2/(R+S) := by MUL from=FlowRate factor=p
~~~

- In the conditions file, `SIGN` compares a declared continuous base scalar against zero, as in `R>0` or `S >= 0`. Strict and weak comparisons include `\ge` and `\le`. The constraint filters reachable branches while preserving magnitude. Nonnegative values can still be zero.
- `DIV from=A factor=R+S` divides both sides by the entire expression `R+S`. Use `MUL` for multiplication. Write the factor without spaces. Both operations check dimensions and domains and require a nonzero factor for reversibility. For example, `CASE when=Q:1 via=DIV from=A factor=Q` divides in the positive-flow branch.
- `BOUND` checks dimensions and denominators, then uses sign combinations, integer powers and cancellation after clearing denominators. With `from=A`, the entire left operand must match one side of A. The checker compares the other side against the right operand. This standalone check introduces no assumption or reusable equation. A nonnegative S alone cannot establish R+S>R.
- All four rules are limited to ordinary mode. General inequalities and consistency of assumptions remain outside the checker’s scope.

## v0.8 Products and multiple sums

Start the conditions with `PARAM k`. Use `PROD from=Stage` to multiply each side of an equation family over its range. Nest `\sum` to aggregate channel pairs. Run `fcheck check examples/aggregates/proof.fcheck --no-export` with the cascade [conditions](../examples/aggregates/conditions.fcheck) and [proof](../examples/aggregates/proof.fcheck).

~~~text
Cascade : \prod_{i=1}^{k}(G_i)=\prod_{i=1}^{k}(A_i)*\prod_{i=1}^{k}(B_i) := by PROD from=Stage
Each : \sum_{j=1}^{k}(A_i*B_j)=A_i*\sum_{j=1}^{k}(B_j) := by ALGEBRA range=1..k
Pairs : \sum_{i=1}^{k}(\sum_{j=1}^{k}(A_i*B_j))=\sum_{i=1}^{k}(A_i)*\sum_{j=1}^{k}(B_j) := by SUM from=Each
Scaled : \prod_{i=1}^{k}(2*G_i)=2^k*\prod_{j=1}^{k}(G_j) := by ALGEBRA
~~~

- Verification covers every positive integer k. Parenthesize each body. Bind distinct lowercase letters over independent ranges chosen from `0..k`, `1..k`, `2..k`, `0..k-1` and `1..k-1`. At most eight bindings may be active, counting the free family index i. Shadowed, unbound and out-of-range indices are rejected.
- Inner sums may use outer indices. The checker can verify rectangular sum interchange, separation of factors, counts, telescoping and boundary corrections. A family may contain a sum before applying `SUM` to the whole family. See v0.9 for multiple sizes and two-dimensional arrays.
- `PROD` takes a complete family and produces an equation without range. Zero factors are allowed and are never cancelled. At k=1, `2..k` and `1..k-1` have empty sum 0 and empty product 1. Supported transformations include separating factors, extracting the first or last term and simple reindexing. Index-free scalar expressions allow `^k` or `^{k+1}`.
- `SUBST` can apply a family inside a matching binding range. Merge local cases before applying `SUM` or `PROD` across the family. Identities beyond the supported normalization rules are rejected.

## v0.9 Independent sizes, two-dimensional arrays and variable bounds

Use `m,n` for m branches with n sensors per branch and verify totals by row or column. The checker also handles triangular sums, products that reference outer indices and products whose dimensions vary with size. Run `fcheck check examples/grid/proof.fcheck --no-export` with the [conditions](../examples/grid/conditions.fcheck) and [derivation](../examples/grid/proof.fcheck).

~~~text
Total : \sum_{i=1}^{m}(P_i)=\sum_{j=1}^{n}(\sum_{i=1}^{m}(A_{i,j})) := by SUM from=Branch
Triangle : \sum_{i=1}^{k}(\sum_{j=1}^{i}(B_{i,j}))=\sum_{j=1}^{k}(\sum_{i=j}^{k}(B_{i,j})) := by ALGEBRA
Pairs : \sum_{i=1}^{k}(\sum_{j=1}^{i-1}(1))=k*(k-1)/2 := by ALGEBRA
Scale : \prod_{j=1}^{n}(h)=h^n := by ALGEBRA
~~~

- Declare independent positive integers with `Sizes : m,n,k := by PARAM` or consecutive PARAM statements at the beginning of the conditions. Use distinct lowercase letters. Reserve i for the free family index. JSON includes a `parameters` list and a comma-separated `parameter` string.
- `Samples : A := by ARRAY shape=m,n start=1 dim=1` declares m rows and n columns. Both axes share start (0 or 1). Use `A_{i,j}` or `A_{ij}`. Use `shape=m` for a vector. Omitting shape requires a declared k. Each axis is checked separately without assuming equality or order between sizes.
- Families have one free index. With `range=1..m`, sum over columns inside the equation and apply SUM to the rows. AT accepts 0, 1 or the family size when in range. CHAIN, neighbor offsets, descending binary arrays and local per-item branches remain specific to the original k sequences.
- Sums and products may end at an outer index or one less (`1..i`, `1..i-1`), or start at an outer index with the same size (`i..k`). Arbitrary bound expressions are unsupported. Empty ranges are allowed. Negative term counts are rejected. Interchange must preserve the index pairs and diagonal. Counts, linear and quadratic index sums and selected rectangular and triangular interchanges are supported.
- Products add the dimension exponents of all factors. For a length h, both `\prod_{j=1}^{n}(h)` and `h^n` have dimension length to the power n. Adding `h^m` requires matching dimensions. Summands must have dimensions independent of the summation index. Declared sizes are valid exponents. General symbolic powers are unsupported.
