# fcheck 0.9 writing standard

**English** · [简体中文](writing-standard.zh-CN.md)

Use these instructions to produce a derivation that a person can review and fcheck can replay.

## Deliverables

List any assumptions you added or changed, especially flow direction, zero cases, nonzero denominators, geometry and approximations. Keep the intended conclusion and equivalent reformulations out of the assumptions.

Return two complete UTF-8 Markdown files, **conditions.md** and **proof.md**, each in its own Markdown code fence for copying. Save only the contents inside each fence. Keep `fcheck:` outside code fences in the saved files. Never end with SPLIT. Use MERGE to claim a conclusion across cases. Put declarations, domain conditions and initial equations in the first file. In the second, explain the justification before each step and perform one recognizable operation per step.

List anything left unchecked. If information is missing, give a complete verifiable prefix and identify the missing conditions. Only report a pass if you actually ran fcheck. When revising a failure, inspect the file, label, line, branch and reason in `first_error`. Preserve existing labels, symbols and domains wherever possible.

## Syntax

Each display block needs an HTML directive immediately above it. Only blank lines may intervene. Put the two dollar signs on their own lines. Do not put the actual formulas inside code fences in either saved file.

~~~text
<!-- fcheck: id=E3 rule=SUBST from=E1 using=E2 -->
$$
x=g(z)+g(z)^2
$$
~~~

- Start each ID with an English letter and continue with letters, digits or underscores. IDs are unique across both files. Refer only to earlier labels.
- Use uppercase rules and space-separated key=value pairs. Separate multiple labels with commas. Avoid whitespace within values and use only documented parameters.
- Write one declaration or equation per block. An aligned block may contain complete equations separated by `\\` with `&=` for alignment. Generated IDs end in `_1`, `_2`, and so on. Keep cases outside aligned blocks.
- Prose and inline math are for readers. Write every relation needed later in a labeled display block.
- Prefer integer literals, explicit multiplication with `*`, parentheses, positive integer powers and `\frac{a}{b}`. Write decimals as exact fractions and brace multi-digit exponents. Avoid macros, multiple subscripts and a variable immediately followed by parentheses.
- Omit PARAM for ordinary expressions. For a symbolic number of equations, sums or shifted indices, start the conditions with PARAM.

## Rule selection

| Location | Directive | Meaning |
|---|---|---|
| Conditions | DECLARE dim=L^3T^-1 | Declare one symbol. Use M, L, T, Θ and integer exponents, or 1 for dimensionless quantities. |
| Conditions | DECLARE kind=binary dim=1 | Check both 0 and 1. |
| Conditions | DECLARE kind=enum size=4 dim=1 | Define states 0 through 3 and explain their physical coverage in prose. |
| Conditions | ORDER | Give a descending binary chain such as `a\ge b\ge c`. |
| Conditions | NONZERO | State `S\ne 0` before dividing by S. Symbolic mode requires a single scalar. |
| Conditions | AXIOM | Give a known equation or an explicitly sourced modeling assumption. |
| Proof | ALGEBRA | Check an identity or use `from=A` to compare left-minus-right residuals up to sign. |
| Proof | ADD from=A,B or SUB from=A,B | Add or subtract corresponding sides in the listed order. |
| Proof | SUBST from=A using=B | Replace matching occurrences of B's left side with its right side in A. Use `direction=rl` to reverse. Simplify in a separate step. |

Ordinary mode also supports single-argument functions declared with `kind=func dim=1 arg=1`, indexed names such as `Q_1` and fresh symbols reserved with `kind=derived`. Define each fresh symbol once with DEFINE and `u\overset{\mathrm{def}}{=}x+y`. Put piecewise values on the right and define the same symbol in every branch.

Use `occurrence=2` for the second match, scanning left before right. Multiple replacements in `using=A,B` are simultaneous unless `mode=sequential` is specified. The form `using=A_i index=i:1..3` requires three existing equations.

DIFF checks an explicit derivative such as `\frac{\mathrm{d}}{\mathrm{d}x}(x^2)=2x`. Declare the independent variable with `kind=independent` and fixed quantities with `kind=const`. Supported functions include sine, cosine and the exponential.

TRUNCATE checks polynomial truncation, for example `(1+h)^2\overset{\operatorname{drop}_{\ge 2}(h)}{=}1+2h`. Comma-separated perturbations use total degree. This establishes no error bound. Neither DIFF nor TRUNCATE produces an exact equation for later citation.

## Arbitrary positive k

- For a single size k, the first PARAM block contains k. Use single-letter names. Reserve i and k and keep scalar and array names distinct.
- ARRAY with `start=0 dim=L^3T^-1` declares an array such as F from 0 through k. Use `start=1` to begin at 1. The optional `kind=descending_binary` requires dimension 1 and a justified ordering.
- Write a family as `F_{i-1}-F_i=q_i` with `range=1..k`. Supported ranges are `0..k`, `1..k`, `2..k`, `0..k-1` and `1..k-1`. Check endpoints even for k=1.
- SUM from=A sums the complete family. Omit range on the result. Parenthesize the body as in `\sum_{i=1}^{k}(q_i)`. Choose a free dummy index. ALGEBRA can check linearity, constant factors, shifts, boundary corrections and telescoping.
- SUBST can use a family within the same range or a sum with matching limits. AT from=A at=k selects the last term. Endpoints 0 and 1 must belong to the range for every k.
- CHAIN range=1..k from=Link end=End checks the target residual G at k against End and the difference G(i−1)−G(i) against Link.
- Symbolic mode supports polynomials with positive integer denominators. Avoid variable denominators, arbitrary functions, DEFINE, DIFF, TRUNCATE and multi-source substitution.

## Branches

Compare a continuous variable with zero, or a binary variable with zero or one. Use at most one cases block per equation. Each row must be reachable and every allowed state must match exactly one row. Combine tests with commas or `\land`.

~~~text
<!-- fcheck: id=Sign rule=ALGEBRA -->
$$
\operatorname{sgn}(Q)=\begin{cases}
1,&Q>0\\
0,&Q=0\\
-1,&Q<0
\end{cases}
$$
~~~

Declare Q first. SPLIT lists variables such as `Q,q_i`. Use -1, 0 and 1 as sign codes. Nonzero continuous values retain their symbolic magnitude. CASE with `when=Q:-1 from=A` checks the negative branch. Use `via=ADD`, SUB, SUBST or the default ALGEBRA. Global symbolic branches may also use SUM, PROD, AT and CHAIN.

For MERGE use `over=all from=Neg,Zero,Pos` or release specific variables with `over=Q`. Every state must match exactly one source and the residual must agree up to sign. Cite the merged label after release. For local flow, check each sign of `q_i` in the family, merge with `over=q_i range=1..k` and keep `\sgn(q_i)` inside the sum. A global sign and a local sign are distinct.

## Complete example

### conditions.md

~~~markdown
# Conditions

All quantities are dimensionless.

<!-- fcheck: id=Dx rule=DECLARE dim=1 -->
$$
x
$$
<!-- fcheck: id=Dy rule=DECLARE dim=1 -->
$$
y
$$
<!-- fcheck: id=Dz rule=DECLARE dim=1 -->
$$
z
$$
<!-- fcheck: id=A rule=AXIOM -->
$$
x=y^2+y
$$
<!-- fcheck: id=B rule=AXIOM -->
$$
y=z+1
$$
~~~

### proof.md

~~~markdown
# Proof

Replace every y in A using B.

<!-- fcheck: id=S rule=SUBST from=A using=B -->
$$
x=(z+1)^2+(z+1)
$$

Expand and collect like terms.

<!-- fcheck: id=Result rule=ALGEBRA from=S -->
$$
x=z^2+3z+2
$$
~~~

Before delivery, check labels, dimensions, zero cases, endpoints, empty sums and branch scope. Run `fcheck check proof.md --json` and preserve any failing report.

## Plain text and Markdown export

Run `fcheck check examples/plain/proof.fcheck` with the example [conditions](../examples/plain/conditions.fcheck) and [proof](../examples/plain/proof.fcheck). This Lean-inspired format uses the same Rust checker and requires no Lean installation. Write one statement per line using the existing mathematical syntax and rules. Start a comment line with `--`.

~~~text
-- Substitute the pressure drop and isolate the outlet pressure.
Step1 : p-q=2*h := by SUBST from=Balance using=Loss
Step2 : q=p-2*h := by ALGEBRA from=Step1
~~~

After verification succeeds, each `.fcheck` input produces a checkable sibling `.md` file. Files with the generated header are refreshed. Remove the header or save a copy before editing. Unmarked files block export. Failed checks leave previous exports unchanged. Use `--no-export` in CI or read-only directories. JSON lists output paths under `markdown` and reports source line numbers. Standard input uses Markdown.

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
