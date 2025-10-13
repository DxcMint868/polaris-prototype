use anchor_lang::prelude::*;

/// Wrapper representing micro-USDC (token minor unit). 1 USDC == 1_000_000 units.
#[repr(transparent)]
#[derive(AnchorSerialize, AnchorDeserialize, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct UsdcAmount(pub u64);

impl UsdcAmount {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(1);

    pub fn new(v: u64) -> Self {
        Self(v)
    }
    pub fn as_u64(self) -> u64 {
        self.0
    }
    pub fn as_u128(self) -> u128 {
        self.0 as u128
    }

    pub fn checked_add(self, other: Self) -> Option<Self> {
        self.0.checked_add(other.0).map(Self)
    }

    pub fn checked_sub(self, other: Self) -> Option<Self> {
        self.0.checked_sub(other.0).map(Self)
    }

    pub fn saturating_sub(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }
}

/// Helper macro to generate simple u64 newtypes with basic helpers.
macro_rules! new_u64_type {
    ($name:ident, $doc:expr) => {
        #[doc = $doc]
        #[repr(transparent)]
        #[derive(
            AnchorSerialize, AnchorDeserialize, Copy, Clone, Debug, Default, PartialEq, Eq,
        )]
        pub struct $name(pub u64);

        impl $name {
            pub const ZERO: Self = Self(0);
            pub const ONE: Self = Self(1);

            pub fn new(v: u64) -> Self {
                Self(v)
            }
            pub fn as_u64(self) -> u64 {
                self.0
            }
            pub fn as_u128(self) -> u128 {
                self.0 as u128
            }

            pub fn checked_add(self, other: Self) -> Option<Self> {
                self.0.checked_add(other.0).map(Self)
            }

            pub fn checked_sub(self, other: Self) -> Option<Self> {
                self.0.checked_sub(other.0).map(Self)
            }

            pub fn saturating_sub(self, other: Self) -> Self {
                Self(self.0.saturating_sub(other.0))
            }
        }

        impl core::ops::Add for $name {
            type Output = Self;

            fn add(self, other: Self) -> Self {
                Self(self.0 + other.0)
            }
        }

        impl core::ops::Sub for $name {
            type Output = Self;

            fn sub(self, other: Self) -> Self {
                Self(self.0 - other.0)
            }
        }
    };
}

macro_rules! allow_multiply {
    ($type_1:ident, $type_2:ident, $type_result:ident) => {
        impl Mul<$type_2> for $type_1 {
            type Output = $type_result;
            fn mul(self, other: $type_2) -> $type_result {
                $type_result::new(self.inner * other.inner)
            }
        }

        impl Mul<$type_1> for $type_2 {
            type Output = $type_result;
            fn mul(self, other: $type_1) -> $type_result {
                $type_result::new(self.inner * other.inner)
            }
        }

        impl Div<$type_1> for $type_result {
            type Output = $type_2;
            #[track_caller]
            fn div(self, other: $type_1) -> $type_2 {
                if self.inner % other.inner != 0 {
                    let caller = std::panic::Location::caller();

                    phoenix_log!(
                        "WARNING: Expected clean division, but received {:?} / {:?}. Caller: {:?}",
                        self,
                        other,
                        caller
                    );
                }
                $type_2::new(self.inner / other.inner)
            }
        }

        impl Div<$type_2> for $type_result {
            type Output = $type_1;
            #[track_caller]
            fn div(self, other: $type_2) -> $type_1 {
                if self.inner % other.inner != 0 {
                    let caller = std::panic::Location::caller();

                    phoenix_log!(
                        "WARNING: Expected clean division, but received {:?} / {:?}. Caller: {:?}",
                        self,
                        other,
                        caller
                    );
                }
                $type_1::new(self.inner / other.inner)
            }
        }
    };
}

macro_rules! allow_mod {
    ($type_1:ident, $type_2:ident) => {
        impl Rem<$type_2> for $type_1 {
            type Output = u64;
            fn rem(self, other: $type_2) -> u64 {
                self.inner % other.inner
            }
        }
    };
}

new_u64_type!(LpShares, "LP share atomic units");
// new_u64_type!(ContractLots, "Number of option contracts (scaled steps)");
new_u64_type!(OptionSizeStep, "Smallest fractional step for option size");
new_u64_type!(
    OrderSizeStepsPerUnit,
    "Configurable number of steps that make up one full option unit"
);

/// Multiply a per-unit USDC amount by the number of steps, dividing by steps_per_unit.
/// Returns None on overflow or division by zero.
pub fn usdc_from_steps(
    amount_per_unit: UsdcAmount,
    size_steps: u64,
    steps_per_unit: OrderSizeStepsPerUnit,
) -> Option<UsdcAmount> {
    if steps_per_unit.as_u64() == 0 {
        return None;
    }

    let numerator = amount_per_unit.as_u128().checked_mul(size_steps as u128)?;

    let value = numerator.checked_div(steps_per_unit.as_u64() as u128)?;
    if value > u64::MAX as u128 {
        return None;
    }

    Some(UsdcAmount::new(value as u64))
}

/// Helper to multiply two u64 values returning u128 with overflow check.
pub fn checked_mul_u64(a: u64, b: u64) -> Option<u128> {
    (a as u128).checked_mul(b as u128)
}

/// Helper to divide a u128 value by a u64, returning u128.
pub fn checked_div_u128(value: u128, divisor: u64) -> Option<u128> {
    if divisor == 0 {
        return None;
    }
    value.checked_div(divisor as u128)
}
