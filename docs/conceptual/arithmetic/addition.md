# Addition

Addition is a binary operation: it combines two elements and produces one
result. Whether its result stays in the same set is a property of the chosen
domain, not of the `+` symbol alone.

For natural numbers, integers, rationals, reals and complex numbers, addition
is closed when both operands belong to the same domain:

\[
+_S: S \times S \to S
\]

The relevant algebraic structure grows with the available laws and operations.
Under addition alone, naturals form a commutative monoid and integers form a
commutative group. Calling all numeric systems "fields" would be incorrect: a
field also requires multiplication and multiplicative inverses for nonzero
elements.

```mermaid
flowchart TD
    A[Binary operation on S] --> B{Closed in S?}
    B -->|yes| C[Magma]
    C --> D{Associative?}
    D -->|yes| E[Semigroup]
    E --> F{Identity element?}
    F -->|yes| G[Monoid]
    G --> H{Every element has inverse?}
    H -->|yes| I[Group]
    I --> J{Commutative?}
    J -->|yes| K[Abelian group]
```

## Mixed domains

Values from different domains do not define an internal operation on either
input domain. AlphaPrime distinguishes two interpretations:

- embed both values into a compatible common domain and perform its closed
  addition; `Natural + Integer` can therefore produce an `Integer`;
- require a particular result domain and make the calculation partial; asking
  for a `Natural` result may therefore fail.

```mermaid
flowchart TD
    X[Natural and Integer operands] --> Q{Requested semantics}
    Q -->|Canonical common system| Z[Embed in Integer]
    Z --> ZA[Closed Integer addition]
    Q -->|Require Natural result| P[Partial targeted addition]
    P --> OK[Natural result]
    P --> ERR[Domain error]
```

These are different mathematical functions. The specification must additionally
decide whether targeted addition restricts each operand before calculation or
projects only the final result afterwards.

## Laws to verify

For appropriate values `a`, `b` and `c`:

- associativity: `(a + b) + c = a + (b + c)`;
- identity: `a + 0 = a`;
- commutativity: `a + b = b + a`.

Storage overflow is an implementation concern, distinct from these laws.
