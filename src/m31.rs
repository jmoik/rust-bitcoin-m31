use crate::treepp::*;

/// Modulus of the M31 field.
pub const MOD: u32 = (1 << 31) - 1;

/// Push a zero M31 element.
///
/// Output: 0
///
pub fn push_m31_zero() -> Script {
    script! {
        0
    }
}

/// Push a one M31 element.
///
/// Output: 1
///
pub fn push_m31_one() -> Script {
    script! {
        1
    }
}

/// Push a zero twisted M31 element.
///
/// Output: 1 - 2^ 31
///
pub fn push_n31_zero() -> Script {
    // Val64: n31 is same as m31
    script! { 0 }
}

/// Push a one twisted M31 element.
///
/// Output: 2 - 2^31
///
pub fn push_n31_one() -> Script {
    // Val64: n31 is same as m31
    script! { 1 }
}

/// Pull an M31 element from the bottom of the stack.
///
/// Hint:
/// - m31
///
/// Output:
/// - m31
///
pub fn m31_from_bottom() -> Script {
    script! {
        OP_DEPTH OP_1SUB OP_ROLL
    }
}

/// Convert an M31 element into a twisted M31 element.
///
/// Input:
/// - m31
///
/// Output:
/// - n31
///
pub fn m31_to_n31() -> Script {
    // Val64: n31 (twisted) representation not used. This is now identity.
    // Note: n31 operations should not be used with Val64.
    script! {}
}

/// Convert a twisted M31 element into an M31 element.
///
/// Input:
/// - n31
///
/// Output:
/// - m31
///
pub fn n31_to_m31() -> Script {
    // Val64: n31 is same as m31, identity
    script! {}
}

/// Add a twisted M31 element to an M31 element.
///
/// Input:
/// - m31 representing a
/// - n31 representing b
///
/// Output:
/// - m31 representing a + b
///
pub fn m31_add_n31() -> Script {
    // Val64: n31 is same as m31, use m31_add
    m31_add()
}

/// Add an M31 element to a twisted M31 element.
///
/// Input:
/// - n31 representing a
/// - m31 representing b
///
/// Output:
/// - n31 representing a + b
///
pub fn n31_add_m31() -> Script {
    // Val64: n31 is same as m31, use m31_add
    m31_add()
}

fn m31_adjust() -> Script {
    // Val64: all values are unsigned, so "< 0" is never true.
    // After subtraction, we use conditional swap to avoid negatives.
    // After addition, we check >= MOD.
    // This function is a no-op for Val64 but kept for compatibility.
    script! {}
}

fn n31_adjust() -> Script {
    // Val64: n31 representation is incompatible. This is now a no-op.
    script! {}
}

/// Add two M31 elements.
///
/// Input:
/// - m31
/// - m31
///
/// Output:
/// - m31
///
pub fn m31_add() -> Script {
    script! {
        // a + b mod MOD (Val64: no negatives)
        OP_ADD
        OP_DUP { MOD } OP_GREATERTHANOREQUAL
        OP_IF { MOD } OP_SUB OP_ENDIF
    }
}

/// Add two twisted M31 elements.
///
/// Input:
/// - n31
/// - n31
///
/// Output:
/// - n31
///
pub fn n31_add() -> Script {
    // Val64: n31 is same as m31, use m31_add
    m31_add()
}

/// Double an M31 element.
///
/// Input:
/// - m31
///
/// Output:
/// - m31
///
pub fn m31_double() -> Script {
    script! {
        OP_DUP
        m31_add
    }
}

/// Double a twisted M31 element.
///
/// Input:
/// - n31
///
/// Output:
/// - n31
///
pub fn n31_double() -> Script {
    // Val64: n31 is same as m31, use m31_double
    m31_double()
}

/// Subtract two M31 elements.
///
/// Input:
/// - m31 representing a
/// - m31 representing b
///
/// Output:
/// - m31 representing a - b
///
pub fn m31_sub() -> Script {
    script! {
        // a - b mod MOD (Val64: can't go negative)
        OP_2DUP OP_GREATERTHANOREQUAL
        OP_IF
            OP_SUB
        OP_ELSE
            // b > a: result = MOD - (b - a)
            OP_SWAP OP_SUB
            { MOD } OP_SWAP OP_SUB
        OP_ENDIF
    }
}

/// Subtract two twisted M31 elements.
///
/// Input:
/// - n31 representing a
/// - n31 representing b
///
/// Output:
/// - n31 representing a - b
///
pub fn n31_sub() -> Script {
    // Val64: n31 is same as m31, use m31_sub
    m31_sub()
}

/// Negate an M31 element.
///
/// Input:
/// - m31
///
/// Output:
/// - m31
///
pub fn m31_neg() -> Script {
    script! {
        { MOD }
        OP_SWAP
        OP_SUB
        OP_DUP { MOD } OP_EQUAL OP_IF
            OP_DROP 0
        OP_ENDIF
    }
}

/// Negate a twisted M31 element.
///
/// Input:
/// - n31
///
/// Output:
/// - n31
///
pub fn n31_neg() -> Script {
    // Val64: n31 is same as m31, use m31_neg
    m31_neg()
}

/// Convert an M31 element into the bit representation, in an low-endian manner.
///
/// Output:
/// - bits (higher bits first, then lower bits, which are closer to the top of the stack)
///
pub fn m31_to_bits() -> Script {
    script! {
        for i in 0..30 {
            OP_DUP
            { 1 << (30 - i) } OP_GREATERTHANOREQUAL
            OP_SWAP OP_OVER
            OP_IF { 1 << (30 - i) } OP_SUB OP_ENDIF
        }
    }
}

pub(crate) fn m31_mul_common() -> Script {
    script! {
        0
        OP_SWAP
        // Val64: keep b as m31 (no n31 conversion)
        OP_DUP
        m31_double
        OP_2DUP
        m31_add
        // stack: 0, b, 2b, 3b (all m31)
        0
        OP_FROMALTSTACK
        OP_IF
            3 OP_PICK
            m31_add
        OP_ENDIF
        m31_double
        m31_double
        for _ in 0..14 {
            OP_FROMALTSTACK
            OP_FROMALTSTACK
            OP_SWAP OP_DUP OP_ADD OP_ADD
            4 OP_SWAP OP_SUB OP_PICK
            m31_add
            m31_double
            m31_double
        }
        OP_FROMALTSTACK
        OP_FROMALTSTACK
        OP_SWAP OP_DUP OP_ADD OP_ADD
        4 OP_SWAP OP_SUB OP_PICK
        m31_add
        OP_TOALTSTACK
        OP_2DROP OP_2DROP
        OP_FROMALTSTACK
    }
}

/// Multiply two M31 elements.
///
/// Input:
/// - m31
/// - m31
///
/// Output:
/// - m31
///
pub fn m31_mul() -> Script {
    script! {
        m31_to_bits
        for _ in 0..31 {
            OP_TOALTSTACK
        }
        m31_mul_common
    }
}

/// Square an M31 element.
///
/// Input:
/// - m31
///
/// Output:
/// - m31
///
pub fn m31_square() -> Script {
    script! {
        OP_DUP
        m31_mul
    }
}

/// Multiply an M31 by a constant
///
/// Input:
/// - m31
///
/// Output:
/// - m31
///
pub fn m31_mul_by_constant(constant: u32) -> Script {
    let mut naf = find_naf(constant);

    if naf.len() > 3 {
        let len = naf.len();
        if naf[len - 2] == 0 && naf[len - 3] == -1 {
            naf[len - 3] = 1;
            naf[len - 2] = 1;
            naf.resize(len - 1, 0);
        }
    }

    let mut cur = 0usize;
    let mut script_bytes = vec![];

    let double = m31_double();
    while cur < naf.len() && naf[cur] == 0 {
        script_bytes.extend_from_slice(double.as_bytes());
        cur += 1;
    }

    if cur < naf.len() {
        if naf[cur] == 1 {
            script_bytes.extend_from_slice(&[0x76]); // OP_DUP
            script_bytes.extend_from_slice(double.as_bytes());
            cur += 1;
        } else if naf[cur] == -1 {
            script_bytes.extend_from_slice(
                script! {
                    OP_DUP m31_neg OP_SWAP
                }
                .as_bytes(),
            );
            script_bytes.extend_from_slice(double.as_bytes());
            cur += 1;
        } else {
            unreachable!()
        }
    } else {
        script_bytes.extend_from_slice(
            script! {
                OP_DROP { 0 }
            }
            .as_bytes(),
        );

        return Script::from(script_bytes);
    }

    if cur < naf.len() {
        while cur < naf.len() {
            if naf[cur] == 0 {
                script_bytes.extend_from_slice(double.as_bytes());
            } else if naf[cur] == 1 {
                script_bytes.extend_from_slice(
                    script! {
                        OP_SWAP OP_OVER m31_add OP_SWAP
                    }
                    .as_bytes(),
                );
                if cur != naf.len() - 1 {
                    script_bytes.extend_from_slice(double.as_bytes());
                }
            } else if naf[cur] == -1 {
                script_bytes.extend_from_slice(
                    script! {
                        OP_SWAP OP_OVER m31_sub OP_SWAP
                    }
                    .as_bytes(),
                );
                if cur != naf.len() - 1 {
                    script_bytes.extend_from_slice(double.as_bytes());
                }
            }
            cur += 1;
        }
    }

    script_bytes.extend_from_slice(&[0x75]); // OP_DROP
    Script::from(script_bytes)
}

/// Compute the NAF (non-adjacent form) of num
/// Adapted from https://github.com/arkworks-rs/algebra/blob/master/ff/src/biginteger/arithmetic.rs
pub fn find_naf(mut num: u32) -> Vec<i8> {
    let mut res = vec![];

    while num != 0 {
        let z: i8;
        if num % 2 == 1 {
            z = 2 - (num % 4) as i8;
            if z >= 0 {
                num -= z as u32;
            } else {
                num += (-z) as u32;
            }
        } else {
            z = 0;
        }
        res.push(z);
        num >>= 1;
    }

    res
}

#[cfg(test)]
mod test {
    use rand::{Rng, SeedableRng};
    use rand_chacha::ChaCha20Rng;

    use super::*;

    #[test]
    fn test_m31_add() {
        let mut prng = ChaCha20Rng::seed_from_u64(0u64);
        eprintln!("m31 add: {}", m31_add().len());

        for _ in 0..100 {
            let a: u32 = prng.gen();
            let b: u32 = prng.gen();

            let a_m31 = a % MOD;
            let b_m31 = b % MOD;
            let sum_m31 = (a_m31 + b_m31) % MOD;

            let script = script! {
                { a_m31 }
                { b_m31 }
                m31_add
                { sum_m31 }
                OP_EQUAL
            };
            let exec_result = execute_script(script);
            assert!(exec_result.success);
        }
    }

    #[test]
    fn test_m31_sub() {
        let mut prng = ChaCha20Rng::seed_from_u64(0u64);
        eprintln!("m31 sub: {}", m31_sub().len());

        for _ in 0..100 {
            let a: u32 = prng.gen();
            let b: u32 = prng.gen();

            let a_m31 = a % MOD;
            let b_m31 = b % MOD;
            let diff_m31 = (MOD + a_m31 - b_m31) % MOD;

            let script = script! {
                { a_m31 }
                { b_m31 }
                m31_sub
                { diff_m31 }
                OP_EQUAL
            };
            let exec_result = execute_script(script);
            assert!(exec_result.success);
        }
    }

    #[test]
    fn test_m31_to_bits() {
        let mut prng = ChaCha20Rng::seed_from_u64(0u64);

        for _ in 0..100 {
            let a: u32 = prng.gen();
            let m31 = a % MOD;

            let mut bits = vec![];
            let mut cur = m31;
            for _ in 0..31 {
                bits.push(cur % 2);
                cur >>= 1;
            }
            assert_eq!(cur, 0);

            let script = script! {
                { m31 }
                m31_to_bits
                for i in 0..30 {
                    { bits[i as usize] } OP_EQUALVERIFY
                }
                { bits[30] } OP_EQUAL
            };
            let exec_result = execute_script(script);
            assert!(exec_result.success);
        }
    }

    #[test]
    fn test_m31_square() {
        let mut prng = ChaCha20Rng::seed_from_u64(6u64);
        eprintln!("m31 square: {}", m31_square().len());

        for _ in 0..100 {
            let a: u32 = prng.gen();

            let a_m31 = a % MOD;
            let prod_m31 = ((((a_m31 as u64) * (a_m31 as u64)) % (MOD as u64)) & 0xffffffff) as u32;

            let script = script! {
                { a_m31 }
                m31_square
                { prod_m31 }
                OP_EQUAL
            };
            let exec_result = execute_script(script);
            assert!(exec_result.success);
        }
    }

    #[test]
    fn test_m31_mul() {
        let mut prng = ChaCha20Rng::seed_from_u64(6u64);
        eprintln!("m31 mul: {}", m31_mul().len());

        for _ in 0..100 {
            let a: u32 = prng.gen();
            let b: u32 = prng.gen();

            let a_m31 = a % MOD;
            let b_m31 = b % MOD;
            let prod_m31 = ((((a_m31 as u64) * (b_m31 as u64)) % (MOD as u64)) & 0xffffffff) as u32;

            let script = script! {
                { a_m31 }
                { b_m31 }
                m31_mul
                { prod_m31 }
                OP_EQUAL
            };
            let exec_result = execute_script(script);
            assert!(exec_result.success);
        }
    }

    #[test]
    fn test_m31_mul_by_constant() {
        let mut prng = ChaCha20Rng::seed_from_u64(6u64);

        let mut total_len = 0;
        for _ in 0..100 {
            let a: u32 = prng.gen();
            let b: u32 = prng.gen();

            let a_m31 = a % MOD;
            let b_m31 = b % MOD;

            let mul_script = m31_mul_by_constant(b_m31);
            total_len += mul_script.len();

            let prod_m31 = ((((a_m31 as u64) * (b_m31 as u64)) % (MOD as u64)) & 0xffffffff) as u32;

            let script = script! {
                { a_m31 }
                { mul_script.clone() }
                { prod_m31 }
                OP_EQUAL
            };
            let exec_result = execute_script(script);
            assert!(exec_result.success);
        }

        eprintln!("m31 mul_by_constant: {}", total_len as f64 / 100.0);
    }

    #[test]
    fn test_m31_neg() {
        let mut prng = ChaCha20Rng::seed_from_u64(6u64);
        eprintln!("m31 neg: {}", m31_neg().len());

        for _ in 0..100 {
            let a: u32 = prng.gen();

            let a_m31 = a % MOD;
            let b_m31 = MOD - a_m31;

            let script = script! {
                { a_m31 }
                m31_neg
                { b_m31 }
                OP_EQUAL
            };
            let exec_result = execute_script(script);
            assert!(exec_result.success);
        }

        let script = script! {
                { 0 }
                m31_neg
                { 0 }
                OP_EQUAL
            };
        let exec_result = execute_script(script);
        assert!(exec_result.success);
    }
}
