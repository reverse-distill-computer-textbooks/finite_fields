"""F_2[x]/(x^4+x+1), encoded by four coefficient bits."""
MODULUS = 0b10011


def mul(a, b):
    assert 0 <= a < 16 and 0 <= b < 16
    product = 0
    for _ in range(4):
        if b & 1:
            product ^= a
        a <<= 1
        if a & 16:
            a ^= MODULUS
        b >>= 1
    return product


def trace(a):
    total = 0
    for _ in range(4):
        total ^= a
        a = mul(a,a)
    assert total in (0,1)
    return total


def reference(a, b):
    # Form all coefficients first, then eliminate leading terms.
    poly = 0
    for i in range(4):
        for j in range(4):
            poly ^= (((a>>i)&(b>>j)&1) << (i+j))
    for degree in (6,5,4):
        if (poly >> degree) & 1:
            poly ^= MODULUS << (degree-4)
    return poly


def check():
    for a in range(16):
        for b in range(16):
            assert mul(a,b) == reference(a,b)
            assert trace(a^b) == trace(a)^trace(b)
            for c in range(16):
                assert mul(mul(a,b),c) == mul(a,mul(b,c))
                assert mul(a,b^c) == mul(a,b)^mul(a,c)
        assert sum(mul(a,b) == 1 for b in range(16)) == int(a != 0)
    assert sum(trace(a) for a in range(16)) == 8


if __name__ == "__main__":
    check()
    print("products: 256; field-law triples: 4096; trace-linearity pairs: 256")
    print(f"x^3 * x = 0x{mul(8,2):x}; trace(x^3) = {trace(8)}")
