use ark_ff::{fields::*, MontFp};

use crate::*;

pub type Fq2 = Fp2<Fq2Config>;

pub struct Fq2Config;

impl Fp2Config for Fq2Config {
    type Fp = Fq;

    /// NONRESIDUE = -1
    const NONRESIDUE: Fq = MontFp!("-1");

    /// Coefficients for the Frobenius automorphism.
    const FROBENIUS_COEFF_FP2_C1: &'static [Fq] = &[
        // Fq(-1)**(((q^0) - 1) / 2)
        Fq::ONE,
        // Fq(-1)**(((q^1) - 1) / 2)
        MontFp!("-1"),
    ];

    #[inline(always)]
    fn mul_fp_by_nonresidue_in_place(fp: &mut Self::Fp) -> &mut Self::Fp {
        fp.neg_in_place()
    }

    #[inline(always)]
    fn sub_and_mul_fp_by_nonresidue(y: &mut Self::Fp, x: &Self::Fp) {
        *y += x;
    }

    #[inline(always)]
    fn mul_fp_by_nonresidue_plus_one_and_add(y: &mut Self::Fp, x: &Self::Fp) {
        *y = *x;
    }

    fn mul_fp_by_nonresidue_and_add(y: &mut Self::Fp, x: &Self::Fp) {
        y.neg_in_place();
        *y += x;
    }

    // The Ziren precompiles. They read and write the two coefficients as
    // little-endian 32-bit words, which is how `QuadExtField` holds them:
    // `c0` then `c1`, each a `BigInt` of `u64` limbs.
    #[cfg(target_os = "zkvm")]
    #[inline(always)]
    fn try_add_assign(a: &mut Fp2<Self>, b: &Fp2<Self>) -> bool {
        unsafe {
            let a = a as *mut Fp2<Self> as *mut u32;
            zkm_lib::syscall_bls12381_fp2_addmod(a, b as *const Fp2<Self> as *const u32);
        }
        true
    }

    #[cfg(target_os = "zkvm")]
    #[inline(always)]
    fn try_sub_assign(a: &mut Fp2<Self>, b: &Fp2<Self>) -> bool {
        unsafe {
            let a = a as *mut Fp2<Self> as *mut u32;
            zkm_lib::syscall_bls12381_fp2_submod(a, b as *const Fp2<Self> as *const u32);
        }
        true
    }

    #[cfg(target_os = "zkvm")]
    #[inline(always)]
    fn try_mul_assign(a: &mut Fp2<Self>, b: &Fp2<Self>) -> bool {
        unsafe {
            let a = a as *mut Fp2<Self> as *mut u32;
            zkm_lib::syscall_bls12381_fp2_mulmod(a, b as *const Fp2<Self> as *const u32);
        }
        true
    }

    #[cfg(target_os = "zkvm")]
    #[inline(always)]
    fn try_square_in_place(a: &mut Fp2<Self>) -> bool {
        unsafe {
            let a = a as *mut Fp2<Self> as *mut u32;
            zkm_lib::syscall_bls12381_fp2_mulmod(a, a as *const u32);
        }
        true
    }
}
