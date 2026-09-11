# AlphaPrime design principles

This document is the standing design contract for AlphaPrime. It records
project-wide premises that apply repeatedly and are therefore not ADRs.

ADRs record concrete choices, trade-offs and exceptions. SDD specifications
apply these principles to one concept. Technical notes explain the resulting
Rust implementation.

## P-01 — Learn by implementing the concept

AlphaPrime may deliberately implement fundamental mathematical or physical
concepts already available elsewhere when doing so creates understanding. “Do
not reinvent the wheel” applies to incidental infrastructure, not automatically
to the concept being studied.

## P-02 — Preserve the mathematical universe

`N`, `Z`, `Q`, `R` and `C` denote their full mathematical domains. A domain may
admit several exact, symbolic, bounded, lazy or approximate computational
representations. A representation is not allowed to silently redefine the
domain.

For example, IEEE-754 storage can participate in the real-number subsystem, but
its finite values, infinities, NaNs, rounding and partial operations must be
modeled honestly. `R` is the domain; a machine representation declares which
part and which semantics it realizes.

## P-03 — Every operation declares validity

Every operation must specify:

- input domains and codomain;
- whether it is closed;
- whether it is total or partial;
- whether it is exact or approximate;
- required invariants and preserved laws;
- compile-time and runtime validation paths;
- representation failures separately from mathematical domain failures.

No operation may rely on an undocumented idea of “compatible numbers”.

## P-04 — Compile-time first is mandatory

Anything that stable Rust can compute, reject or prove from statically available
information must be handled at compile time. This includes type compatibility,
domain relationships, dimensions, static bounds, operation availability and
constant evaluation.

The validation order is mandatory:

1. make invalid states or operations unrepresentable in the type system;
2. evaluate in `const` context when the inputs are compile-time values;
3. use a typed checked result only when the relevant value is genuinely dynamic;
4. expose unchecked behavior only behind an explicit safety contract.

A runtime-only path must document which information is unavailable at compile
time or which stable-Rust limitation prevents const evaluation. Convenience is
not sufficient justification.

```mermaid
flowchart TD
    K[Known statically?] -->|yes| T[Encode in types or const parameters]
    T --> C[Compile-time rejection or const evaluation]
    K -->|no| R[Checked runtime API]
    R --> E[Typed success or failure]
```

## P-05 — Static and dynamic APIs may coexist

Compile-time guarantees are the canonical API. A dynamic checked API may exist
for runtime data when it preserves the same semantics and makes failure
explicit. The two paths must have equivalence tests wherever their domains
overlap.

## P-06 — Strong types carry meaning

Domain membership, exactness, approximation, bounds and other semantic facts
belong in types when known statically. Primitive storage types are implementation
details and must not leak as substitutes for mathematical concepts.

## P-07 — Expected invalidity never panics

Expected domain or representation failures use typed results. Public APIs must
not panic for ordinary invalid inputs. Values are fully initialized and valid
after construction; partial initialization is not part of the public model.

## P-08 — Structures remain distinct from elements

An element belongs to a domain. An algebraic structure identifies a carrier,
operations and laws. AlphaPrime may provide ergonomic facades, but must not erase
that distinction in the semantic model.

## P-09 — Laws require evidence

Traits and type bounds state obligations; they do not prove mathematical laws.
Each law must name its evidence: exhaustive checking, compile-fail tests,
property tests, formal proof or a documented trusted assumption.

## P-10 — Abstraction follows informed examples

Higher algebra guides terminology and avoids known dead ends, but AlphaPrime
does not require the entire hierarchy before implementing a concrete concept.
Reusable structures are extracted from deliberately varied domains and may be
refined when later concepts provide new evidence.

## P-11 — Documentation is part of the feature

Every concept has conceptual and technical documentation, an SDD specification,
law and validity tables, and at least one Mermaid or C4 diagram. ADRs are added
only for architectural decisions, not for personal study or publishing flows.

## P-12 — Prefer value semantics

Public mathematical objects prefer owned, fully valid values. References and
shared ownership are introduced for a demonstrated lifetime, size or identity
requirement, not as the default API shape.

## P-13 — Extensibility is contractual

New domains, representations and operations should integrate by satisfying
explicit contracts. Avoid closed central enums and dispatch tables that require
editing unrelated implementations whenever the mathematical universe grows.

## P-14 — Human and AI review are deliberately asymmetric

The human owns the architecture and production implementation. The AI acts as
an independent reviewer, validator, test author and documentation maintainer.
The AI must challenge assumptions rather than merely restate the author's
intent.

Tests are written in cooperation, with a meaningful independent AI pass. This
is a quality control mechanism: the author naturally shares the implementation's
mental model and can overlook boundary conditions, invalid states, degenerate
inputs or alternative interpretations. An independent test pass is specifically
expected to search those grey and dark areas.

The test suite is not considered robust merely because it is green. Review must
also ask which behaviors are untested, which laws are only assumed and which
tests may encode the same mistaken assumption as the implementation.

## Influence

These principles extrapolate the philosophy documented by the
[Zero project](https://github.com/zerodaycode/Zero): learn foundational library
design by implementing it, prefer strong types and compile-time processing,
offer checked runtime alternatives where appropriate, avoid exceptional control
flow for expected failures, and design extensible public APIs. Its
[Physics library documentation](https://github.com/zerodaycode/Zero/blob/main/zero/ifc/physics/README.md)
also demonstrates compile-time quantities, strong types, dimensional
compatibility and user-defined extensions.
