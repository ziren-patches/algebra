#[cfg(feature = "scalar_field")]
pub mod fr;
#[cfg(feature = "scalar_field")]
pub use self::fr::*;

#[cfg(all(feature = "curve", not(target_os = "zkvm")))]
pub mod fq;
#[cfg(all(feature = "curve", target_os = "zkvm"))]
#[path = "fq_zkvm.rs"]
pub mod fq;
#[cfg(feature = "curve")]
pub use self::fq::*;

#[cfg(feature = "curve")]
pub mod fq2;
#[cfg(feature = "curve")]
pub use self::fq2::*;

#[cfg(feature = "curve")]
pub mod fq6;
#[cfg(feature = "curve")]
pub use self::fq6::*;

#[cfg(feature = "curve")]
pub mod fq12;
#[cfg(feature = "curve")]
pub use self::fq12::*;

#[cfg(all(feature = "curve", test))]
mod tests;
