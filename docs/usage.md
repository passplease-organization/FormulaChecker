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

Inputs are UTF-8 and read-only. The default conditions file is next to the proof. Exactly one conditions file is allowed. Use a separate file for each input. Standard input replaces the proof when its argument is a single dash.

| Exit | Report | Interpretation |
|---|---|---|
| 0 | VERIFIED | All submitted steps passed under the supplied assumptions. |
| 1 | INVALID_STEP, MISSING_CONDITION, UNSUPPORTED or RESOURCE_LIMIT | The proof could not be established. |
| 2 | PARSE_ERROR or a command-line diagnostic | Correct the input or invocation. |

Read `first_error` for the file, line, label, branch and reason where available. The `steps` array contains accepted steps. Fields `checked` and `remaining` count states checked at a step and still active afterwards. The report gives the peak in `peak_branches` and the final count in `branches`.

## Markdown and ordinary algebra

See the [writing standard](writing-standard.md) for syntax and a complete pair of files. Each display block requires a directive. Place double dollar signs on separate lines. Prose, inline math and fenced code carry no proof authority.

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

Symbolic mode permits single-letter scalars and arrays, binary and enum states, ORDER and NONZERO on one scalar. Variable denominators, nested sums, piecewise differentiation, continuity and limits are unsupported.

## Resource limits

The parser allows 96 recursive levels and an expression tree depth of 128. Integer literals have at most 4,300 digits. Dimension exponents use signed 64-bit integers. Ordinary ADD and SUB accept at most 128 sources. Each substitution round has a 50,000-node budget and depth limit of 128. A polynomial multiplication permits 50,000 term pairs and degree 256. Each branch expansion allows up to 4,096 states. Exceeding these resource limits returns RESOURCE_LIMIT.
