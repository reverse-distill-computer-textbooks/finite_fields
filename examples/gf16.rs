//! F_2[x]/(x^4+x+1), encoded by four coefficient bits.
const MODULUS: u8 = 0b10011;

fn mul(mut a:u8,mut b:u8)->u8 {
    assert!(a < 16 && b < 16);
    let mut p=0;
    for _ in 0..4 {
        if b&1 != 0 {p^=a;}
        a<<=1;
        if a&16 != 0 {a^=MODULUS;}
        b>>=1;
    }
    p
}

fn trace(mut a:u8)->u8 {
    let mut t=0;
    for _ in 0..4 {t^=a; a=mul(a,a);}
    assert!(t<2);
    t
}

fn reference(a:u8,b:u8)->u8 {
    let mut p=0;
    for i in 0..4 { for j in 0..4 { p^=((a>>i)&(b>>j)&1)<<(i+j); }}
    for k in (4..=6).rev() { if p>>k&1!=0 {p^=MODULUS<<(k-4);} }
    p
}

fn check() {
    for a in 0..16 {
        for b in 0..16 {
            assert_eq!(mul(a,b),reference(a,b));
            assert_eq!(trace(a^b),trace(a)^trace(b));
            for c in 0..16 {
                assert_eq!(mul(mul(a,b),c),mul(a,mul(b,c)));
                assert_eq!(mul(a,b^c),mul(a,b)^mul(a,c));
            }
        }
        assert_eq!((0..16).filter(|&b|mul(a,b)==1).count(),usize::from(a!=0));
    }
    assert_eq!((0..16).map(trace).sum::<u8>(),8);
}

fn main() {
    check();
    println!("products: 256; field-law triples: 4096; trace-linearity pairs: 256");
    println!("x^3 * x = 0x{:x}; trace(x^3) = {}",mul(8,2),trace(8));
}

#[test]
fn all_field_elements() { check(); }
