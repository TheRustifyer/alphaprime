# The real numbers

The real numbers, denoted by ℝ, form the number line without gaps. They contain
the rational numbers and also irrational values such as `sqrt(2)` and `pi`.
One rigorous characterization is that ℝ is a **complete ordered field**: it has
the field operations, a compatible total order and the least-upper-bound
property.

```mermaid
flowchart TD
    R[Real numbers ℝ] --> O[Compatible total order]
    R --> F[Field structure]
    R --> K[Completeness]
    F --> AG[Additive abelian group]
    AG --> A[Addition is closed and associative]
    AG --> Z[Zero is the identity]
    AG --> I[Every real has an additive inverse]
    AG --> C[Addition is commutative]
```

## Addition on ℝ

Real addition is an internal binary operation:

\[
+_{\mathbb R}: \mathbb R \times \mathbb R \longrightarrow \mathbb R
\]

It is not merely a machine instruction over bytes. Together with zero and
additive inverses, it gives ℝ an additive abelian-group structure. Its laws are:

- closure: `a + b` is real;
- associativity: `(a + b) + c = a + (b + c)`;
- identity: `a + 0 = 0 + a = a`;
- inverse: `a + (-a) = 0`;
- commutativity: `a + b = b + a`.

## Domain and representation

ℝ is the mathematical domain. A program can represent real values in several
ways: exact rationals embedded in ℝ, symbolic expressions, computable reals,
intervals or finite floating-point approximations. No single one of these
redefines ℝ.

A finite IEEE-754 value denotes a dyadic rational and therefore a real number,
but IEEE-754 addition rounds. Consequently, its computational addition can fail
to preserve laws of exact real addition. For example, with binary64 values:

\[
(10^{16} + (-10^{16})) + 1 = 1
\]

while the other evaluation order rounds `-10^16 + 1` back to `-10^16`, giving:

\[
10^{16} + ((-10^{16}) + 1) = 0
\]

AlphaPrime therefore distinguishes the abstract operation from each concrete
realization and states which laws that realization preserves.

