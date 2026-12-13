# Start here

A finite field is not merely a finite set of residues: every nonzero element must be invertible. This guide connects field construction, polynomial structure and applications without confusing an abstract operation with a particular representation.

![Study progression](images/structure.svg)

## Finite field arithmetic lab

Represent GF(16) by four coefficient bits and reduce products using x⁴+x+1. The lab checks the shift-and-reduce routine against schoolbook polynomial multiplication, then verifies trace linearity and the finite-field laws by exhaustive enumeration. The representation uses four coefficient bits.

[Lab notes and commands](examples/gf16.md) · [Python source](examples/gf16.py) · [Rust source](examples/gf16.rs)

## How to read the guide

Follow the chapter index in order on the first pass. Use the original worked examples to practice applying each tool, then answer the review questions without looking. Section numbers point into the book's structure; the headings and explanations are original.
