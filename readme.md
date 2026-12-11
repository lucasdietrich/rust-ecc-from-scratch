# Elliptic Curve Cryptography from scratch

This is a personal learning project where I implement ECDSA from scratch in Rust. It includes big number arithmetic, finite fields, elliptic curves and ECDSA signatures. I'm really happy with how far I got :) mostly on my own and with very little AI help.

Effort: ~30 hours

Improvements and future work in [todo.md](./todo.md)

## ECDSA usage

[`EcDSA`](src/ecdsa.rs) implements [section 5](#5-ecdsa) of the notes below. `sign` returns `(r, s)`.

```rust
let ecparam = EcParam::secp256r1();
let ecdsa = EcDSA::new(&ecparam);
let scalars = ecparam.scalar_field(); // Z/nZ

let (d, a) = ecparam.secp256r1_reference_test(); // test key pair (d, A = dG)
let e = Elem::new(sha256_to_bn("sample"), scalars); // hashed message
let nonce = BigNum::from_str("0xA6E3C57DD01ABE90086538398355DD4C3B17AA873382B0F24D6129493D8AAD60").unwrap();
let k = Elem::new(nonce, scalars); // nonce: secret, random, never reused

let (r, s) = ecdsa.sign(d, &e, k).unwrap();
assert!(ecdsa.verify(a, e, (r, s)));
```

Run [examples/ecdsa.rs](examples/ecdsa.rs) with `cargo run --example ecdsa`. It signs the RFC 6979 P-256 / SHA-256 test vector (A.2.5), so you can check `(r, s)` against the RFC.

---

# personal notes

> Transcribed from handwritten notes ([personal-notes.PDF](personal-notes.PDF)).
> Scalars (private keys, nonces, signatures) are taken modulo the group order $n$;
> curve coordinates are taken modulo the field prime $p$. The notes sometimes write `[p]`
> where $\bmod n$ is meant. This transcription uses $n$ for those.

---

## 1. Notation

| Symbol                 | Meaning                                                                    |
| ---------------------- | -------------------------------------------------------------------------- |
| $p$                    | prime of the base field $\mathbb{Z}/p\mathbb{Z}$ (e.g. $p = 2^{255} - 19$) |
| $G$                    | generator of $E(\mathbb{Z}/p\mathbb{Z})$                                   |
| $n$                    | order of $G$                                                               |
| $`d \in [\![0, n-1]\!]`$ | private key (*clé privée*)                                                 |
| $A = d\cdot G$             | public key (*clé publique*)                                                |
| $r$ (or $k$)           | nonce, with $R = r\cdot G$                                                     |
| $m$, $e$               | message, and its hash/challenge                                            |
| $s$                    | signature                                                                  |

### Discrete Logarithm Problem (DLP)

```math
A = d \cdot G \quad\Longrightarrow\quad d = \log_G A
```

Computing $A$ from $d$ is easy. Recovering $d$ from $A$ is hard.

---

## 2. Elliptic curve point addition

Curve (short Weierstrass form):

```math
E : y^2 = x^3 + a x + b \pmod p
```

![weierstrass-curve-demo.png](weierstrass-curve-demo.png)

Neutral element and inverses:

```math
P + \mathcal{O} = P, \qquad P + (-P) = \mathcal{O}
```

### 2.1 Addition $P + Q$ with $P \neq Q$

Let $P = (x_1, y_1)$ and $Q = (x_2, y_2)$. The line through $P$ and $Q$ has slope

```math
\lambda = \frac{y_2 - y_1}{x_2 - x_1} \pmod p
```

and equation

```math
y = \lambda (x - x_1) + y_1 .
```

Substitute the line into the curve equation:

```math
\lambda^2 (x - x_1)^2 + 2\lambda (x - x_1) y_1 + y_1^2 = x^3 + a x + b
```

```math
\iff x^3 - \lambda^2 x^2 + \alpha x + \beta = 0
```

for some constants $\alpha$ and $\beta$. The three roots of this cubic are the x-coordinates of the three intersection points:

```math
x^3 - \lambda^2 x^2 + \alpha x + \beta = (x - x_1)(x - x_2)(x - x_3)
= x^3 - (x_1 + x_2 + x_3)\,x^2 + \dots
```

Comparing the $x^2$ coefficients gives $\lambda^2 = x_1 + x_2 + x_3$, so

```math
\boxed{x_3 = \lambda^2 - x_1 - x_2}
```

The third intersection point lies on the line, at $y = \lambda(x_3 - x_1) + y_1$. The sum $P + Q$ is that point reflected across the x-axis:

```math
\boxed{y_3 = \lambda (x_1 - x_3) - y_1}
```

### 2.2 Doubling $P + P$

Differentiate the curve equation implicitly:

```math
2y\frac{dy}{dx} = 3x^2 + a
\quad\Longrightarrow\quad
\lambda = \frac{dy}{dx} = \frac{3x_1^2 + a}{2 y_1} \pmod p
```

Then use the same formulas for $x_3$ and $y_3$, with $x_2 = x_1$.

### 2.3 Scalar multiplication (double-and-add)

To compute $`d\,G`$ with $`d \in [\![0, n-1]\!]`$, do not add $G$ to itself $d$ times. Use the binary expansion of $d$ instead:

```math
G \to 2G \to 4G \to 8G \to \dots
```

Examples:

```math
12\,G = 8G + 4G, \qquad 5\,G = 4G + G = 2(2G) + G, \qquad 9\,G = 2\big(2(2G)\big) + G
```

Scanning the bits of $d$ (e.g. $12 = 1100_2$, $10 = 1010_2$): each bit costs a doubling, and each `1` bit adds $G$.

---

## 3. Modular inverse in $\mathbb{Z}/p\mathbb{Z}$

The inverse $x^{-1}$ is defined by $x^{-1} \cdot x \equiv 1 \pmod p$. There are two ways to compute it.

**Fermat's little theorem.** If $\gcd(a, p) = 1$:

```math
a^{p-1} \equiv 1 \pmod p \quad\Longrightarrow\quad a^{-1} \equiv a^{p-2} \pmod p
```

**Extended Euclidean algorithm.** Find $x$ and $y$ such that

```math
a x + p y = 1 \quad\Longrightarrow\quad a x \equiv 1 \pmod p \quad\Longrightarrow\quad x = a^{-1}
```

---

## 4. Naive (Schnorr-style) signature

### Key setup

```math
A = d\,G
```

### Challenge (Fiat–Shamir)

Interactively, the verifier would send the challenge $e$ after receiving $R$. In the non-interactive version, $e$ is a hash:

```math
e = H(R \,\|\, A \,\|\, m)
```

### Sign

```math
\begin{cases}
R = r\,G \\[2pt]
s = r + e\,d \pmod n
\end{cases}
\quad\longrightarrow\quad \text{signature } (R, s)
```

### Verify

```math
s\,G = (r + e\,d)\,G = r\,G + e\,(d\,G) = R + e\,A
```

The signature is valid if and only if

```math
\boxed{s\,G = R + e\,A}
```

If $`s\,G \neq R + e\,A`$, the signature is rejected.

### Attack: nonce reuse

Suppose the same nonce $r$ is used to sign two messages:

```math
e_1 \to (R, s_1), \qquad e_2 \to (R, s_2)
```

Then

```math
\begin{aligned}
s_1 &= r + e_1 d \pmod n \\
s_2 &= r + e_2 d \pmod n \\
s_1 - s_2 &= (e_1 - e_2)\, d \pmod n
\end{aligned}
```

and the private key can be recovered:

```math
\boxed{d = \frac{s_1 - s_2}{e_1 - e_2} \pmod n}
```

Never reuse a nonce.

---

## 5. ECDSA

Key pair: $`\big(d,\ A = d\,G\big)`$, i.e. (private, public).
Nonce: $0 < k < n$.

### Sign

```math
R = k\,G = (R_x, R_y), \qquad r = R_x \bmod n
```

```math
\boxed{s = k^{-1}\,(e + r\,d) \pmod n}
```

The signature is $(r, s)$.

### Verify

```math
w = s^{-1} \bmod n = s^{\,n-2} \bmod n \quad\text{(Fermat)}
```

```math
\begin{cases}
u_1 = e\,w \pmod n \\[2pt]
u_2 = r\,w \pmod n
\end{cases}
```

```math
\boxed{
\begin{aligned}
X &= u_1\,G + u_2\,A \\
X_x &\equiv r \pmod n
\end{aligned}
}
```

The signature is valid if and only if the x-coordinate of $X$ equals $r$ modulo $n$.

### Why it works

Start from the signing equation:

```math
k\,s = e + r\,d \pmod n
\quad\Longrightarrow\quad
k\,s\,G = e\,G + r\,(d\,G) = e\,G + r\,A
```

Multiply both sides by $s^{-1}$:

```math
\underbrace{k\,G}_{R} = \underbrace{e\,s^{-1}}_{u_1}\,G + \underbrace{r\,s^{-1}}_{u_2}\,A
```

```math
\Longrightarrow\quad R = u_1\,G + u_2\,A
```
