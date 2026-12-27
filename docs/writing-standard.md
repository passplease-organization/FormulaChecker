# fcheck 0.6 writing standard

**English** · [简体中文](writing-standard.zh-CN.md)

Use these instructions to produce a derivation that a person can review and fcheck can replay.

## Deliverables

List any assumptions you added or changed, especially flow direction, zero cases, nonzero denominators, geometry and approximations. Keep the intended conclusion and equivalent reformulations out of the assumptions.

Return two complete UTF-8 Markdown files, **conditions.md** and **proof.md**, each in its own Markdown code fence for copying. Save only the contents inside each fence. Put declarations, domain conditions and initial equations in the first file. In the second, explain the justification before each step and perform one recognizable operation per step.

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

- The first PARAM block contains only k. Use single-letter names. Reserve i and k and keep scalar and array names distinct.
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

Declare Q first. SPLIT lists variables such as `Q,q_i`. Use -1, 0 and 1 as sign codes. Nonzero continuous values retain their symbolic magnitude. CASE with `when=Q:-1 from=A` checks the negative branch. Use `via=ADD`, SUB, SUBST or the default ALGEBRA. Global symbolic branches may also use SUM, AT and CHAIN.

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
