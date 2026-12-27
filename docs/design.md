# Design principles

**English** · [简体中文](design.zh-CN.md)

fcheck helps catch missing coefficients, incorrect elimination, invalid domains and overlooked zero-flow cases before a formula enters a calculation.

## Responsibilities

1. The author records symbols, dimensions, assumptions and initial equations in one reviewable conditions file. Explain any change in scope.
2. A human or an AI assistant chooses the derivation and identifies each step, rule and dependency. The checker needs no preset target.
3. The checker replays the steps in order. Missing assumptions, parse failures and unsupported operations prevent verification. Prose carries no proof authority.
4. A reviewer assesses physical plausibility, consistency of assumptions, the validity of approximations and whether the result answers the original question.

## Verification model

- **Exact arithmetic.** Use integers and rational coefficients. Check nonzero conditions before division. Compare expressions or equation residuals symbolically. Structural substitution works on expression trees.
- **Scoped branches.** Every allowed state must match exactly one case. A merged statement must follow in each branch. Released local assumptions cannot be reused. Authors are responsible for the physical coverage of enumerated scenarios.
- **Symbolic families.** Keep k symbolic for statements about every positive integer. Check local directions before summing. Testing a fixed set of port counts cannot establish a general theorem.
- **Explicit approximations.** Formal truncation checks polynomial degree in selected variables. Rigorous error bounds, integration, general limits and unrestricted induction are outside the supported rules.
- **Reviewability.** Results depend on the Rust implementation, pinned dependencies and supplied assumptions. Incorrect acceptance deserves special attention. A pass provides no independent certification for safety-critical use.

## Adding rules

Specify prerequisites, allowed transformations, failure conditions and at least one counterexample that must fail. Keep the writing standard, command reference and version information consistent. Favor reporting uncertainty over accepting a step the checker cannot establish.
