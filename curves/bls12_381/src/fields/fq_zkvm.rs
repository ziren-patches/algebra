//! The base field in the Ziren zkVM.
//!
//! An element is held as the integer itself, not in Montgomery form, so that
//! a multiplication is one system call. `ark-ff` has no backend for that, and
//! this is a [`MontConfig`] whose constants make its Montgomery code a no-op:
//!
//! - `R` is one, so the one of the field is the integer one.
//! - `R2` is the true Montgomery radix. The only code that still does a
//!   Montgomery multiplication is the `const fn` behind `MontFp!` and
//!   `Fp::new`, which multiplies its argument by `R2`: that multiplication
//!   divides by the radix, and so gives the argument back.
//!
//! Every operation that would read or write Montgomery form is overridden
//! below.

use ark_ff::{
    fields::{Fp, Fp384, MontBackend, MontConfig},
    BigInt, BigInteger, MontFp, Zero,
};
use zkm_lib::{syscall_bls12381_fp_addmod, syscall_bls12381_fp_mulmod, syscall_bls12381_fp_submod};

pub struct FqConfig;
pub type Fq = Fp384<MontBackend<FqConfig, 6>>;

type F = Fp<MontBackend<FqConfig, 6>, 6>;

/// The 32-bit words of an element, least significant first, as the system
/// calls take them.
#[inline(always)]
fn words(a: &F) -> *const u32 {
    a.0 .0.as_ptr().cast()
}

#[inline(always)]
fn words_mut(a: &mut F) -> *mut u32 {
    a.0 .0.as_mut_ptr().cast()
}

impl MontConfig<6> for FqConfig {
    const MODULUS: BigInt<6> = BigInt::new([
        0xb9fe_ffff_ffff_aaab,
        0x1eab_fffe_b153_ffff,
        0x6730_d2a0_f6b0_f624,
        0x6477_4b84_f385_12bf,
        0x4b1b_a7b6_434b_acd7,
        0x1a01_11ea_397f_e69a,
    ]);

    const R: BigInt<6> = BigInt::new([1, 0, 0, 0, 0, 0]);

    const R2: BigInt<6> = Self::MODULUS.montgomery_r();

    const GENERATOR: F = MontFp!("2");

    const TWO_ADIC_ROOT_OF_UNITY: F = MontFp!("-1");

    const SMALL_SUBGROUP_BASE: Option<u32> = Some(3);

    const SMALL_SUBGROUP_BASE_ADICITY: Option<u32> = Some(2);

    const LARGE_SUBGROUP_ROOT_OF_UNITY: Option<F> = Some(MontFp!(
        "2988978003585557947763075667640039217377002497190305284839487944917064303631503031957276795389570612581055436501608"
    ));

    #[inline(always)]
    fn add_assign(a: &mut F, b: &F) {
        unsafe { syscall_bls12381_fp_addmod(words_mut(a), words(b)) }
    }

    #[inline(always)]
    fn sub_assign(a: &mut F, b: &F) {
        unsafe { syscall_bls12381_fp_submod(words_mut(a), words(b)) }
    }

    #[inline(always)]
    fn double_in_place(a: &mut F) {
        let b = *a;
        Self::add_assign(a, &b);
    }

    #[inline(always)]
    fn mul_assign(a: &mut F, b: &F) {
        unsafe { syscall_bls12381_fp_mulmod(words_mut(a), words(b)) }
    }

    #[inline(always)]
    fn square_in_place(a: &mut F) {
        let b = *a;
        Self::mul_assign(a, &b);
    }

    /// The host gives the inverse and one multiplication checks it.
    fn inverse(a: &F) -> Option<F> {
        if a.is_zero() {
            return None;
        }
        let mut request = [0u8; 4 + 2 * 48];
        request[..4].copy_from_slice(&48u32.to_be_bytes());
        request[4..52].copy_from_slice(&a.0.to_bytes_be());
        request[52..].copy_from_slice(&Self::MODULUS.to_bytes_be());
        zkm_lib::unconstrained! {
            zkm_lib::io::write(zkm_lib::io::FD_FP_INV, &request);
        }
        let hint: [u8; 48] = zkm_lib::io::read_vec()
            .try_into()
            .expect("the hint is 48 bytes");
        let mut limbs = [0u64; 6];
        for (limb, bytes) in limbs.iter_mut().zip(hint.rchunks_exact(8)) {
            *limb = u64::from_be_bytes(bytes.try_into().unwrap());
        }
        let inverse = Self::from_bigint(BigInt::new(limbs)).expect("the hint is below the modulus");
        let mut product = inverse;
        Self::mul_assign(&mut product, a);
        assert!(product.0 == Self::R, "the hint is the inverse");
        Some(inverse)
    }

    #[inline]
    fn from_bigint(r: BigInt<6>) -> Option<F> {
        (r < Self::MODULUS).then(|| Fp::new_unchecked(r))
    }

    #[inline(always)]
    fn into_bigint(a: F) -> BigInt<6> {
        a.0
    }

    fn sum_of_products<const M: usize>(a: &[F; M], b: &[F; M]) -> F {
        let mut sum = F::zero();
        for (a, b) in a.iter().zip(b) {
            let mut product = *a;
            Self::mul_assign(&mut product, b);
            Self::add_assign(&mut sum, &product);
        }
        sum
    }
}

pub const FQ_ONE: Fq = MontFp!("1");
pub const FQ_ZERO: Fq = MontFp!("0");
