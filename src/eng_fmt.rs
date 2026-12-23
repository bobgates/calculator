//! Module containing trait to format f64 in [engineering
//! notation](https://en.wikipedia.org/wiki/Engineering_notation).  
//!
//! # Examples
//! ```
//! use eng_fmt::FormatEng;
//! let x: f64 = 0.010;
//! let expected = "10.0e-3".to_string();
//! assert_eq!(x.format_eng(None), expected);
//! ```
//!
//! ```
//! use eng_fmt::FormatEng;
//! let x = std::f64::consts::PI;
//! let expected = "3.142".to_string();
//! assert_eq!(x.format_eng(Some(4)), expected);
//! ```
//!
//! ```
//! use eng_fmt::FormatEng;
//! let x = 6.022e-23;
//! let expected = "60.2e-24".to_string();
//! assert_eq!(x.format_eng(None), expected);
//! ```

use core::cmp::Ord;
use core::f64;
use core::option::Option;
use heapless::String;
use heapless::format;

use libm::{ceil, fabs, floor, fmod, log10, pow, round};

pub const EDIT_LENGTH: usize = 22;


/// Trait providing method for formatting numbers in [engineering
/// notation](https://en.wikipedia.org/wiki/Engineering_notation)
pub trait FormatEng {
    /// Method for converting numeric value into formatted string with [engineering
    /// notation](https://en.wikipedia.org/wiki/Engineering_notation)
    fn format_eng(&self, sf: Option<usize>) -> String<EDIT_LENGTH>;
}

impl FormatEng for f64 {
    /// Returns f64 as string in [engineering
    /// notation](https://en.wikipedia.org/wiki/Engineering_notation) with last digit rounded to nearest
    /// rather than truncated.
    ///
    /// # Arguments
    /// - `sf` - Number of significant figures, defaults to 3
    ///
    fn format_eng(&self, sf: Option<usize>) -> String<EDIT_LENGTH> {
        format_eng(*self, sf)
    }
}

/// Returns f64 as string in [engineering
/// notation](https://en.wikipedia.org/wiki/Engineering_notation) with last digit rounded to nearest
/// rather than truncated.
/// # Arguments
/// - `x` - value to be formatted
/// - `sf` - number of significant figures, defaults to 3
pub fn format_eng(x: f64, sf: Option<usize>) -> String<EDIT_LENGTH>  {
    let sf = sf.unwrap_or(3);
    // assert!(sf >= 1, "`format_eng` arg `sf` must be at least 1.");

    if x == 0. {
        return format!("{x:.*}", sf - 1).unwrap();
    }

    let abs_log10 = log10( x.abs());
    let exp_sci: i32 = if abs_log10 >= 0. {
        floor(abs_log10) as i32
    } else {
        ceil(abs_log10) as i32
    } as i32;

    // engineering notation exponent
    let exp_eng: i32 = if abs_log10 >= 0. {
        exp_sci - floor(abs_log10) as i32 % 3
    } else if fmod(abs_log10, 1.0) == 0. && fabs(abs_log10) as u32 % 3 == 0 {
        exp_sci - ceil(abs_log10) as i32 % 3
    } else {
        exp_sci - ceil(abs_log10) as i32 % 3 - 3
    };

    let mut x_base = match exp_eng {
        _ if exp_eng.abs() <= 2 => x,
        _ => x / pow(10_f64, exp_eng as f64),
    };

    // number of digits left of decimal _after_ formatting for engineering notation, should never
    // exceed 3
    let n_left_of_dec: i32 = if abs_log10 > 0. {
        floor(abs_log10) as i32 % 3 + 1
    } else if abs_log10 == 0. {
        1
    } else if fmod(abs_log10, 1.0)== 0. {  // substituted for abs_log10.fract()
        3 - (-(abs_log10 as i32 + 1) % 3)
    } else {
        3 - (-ceil(abs_log10) as i32 % 3)
    };

    // assert!(
    //     n_left_of_dec <= 3,
    //     "n_left_of_dec: {} exceeds 3",
    //     n_left_of_dec
    // );

    let n_dec = sf as i32 - n_left_of_dec;

    // round `x_base` as appropriate
    let exp = sf as i32 - n_left_of_dec;
    // x_base = (x_base * 10_f64.powi(exp)).round() * 10_f64.powi(-exp);
    x_base = round(x_base * pow(10_f64, exp as f64)) * pow(10_f64, -exp as f64);

    // The commented-out code below removes E0 if that's what it should be. 
    // HP doesn't format like that, so I've removed it.
    // match exp_eng {
        // _ if (0..=2).contains(&exp_eng) => format!("{x_base:.*}", n_dec.max(0) as usize).unwrap(),
        // _ => 
       format!("{x_base:.*}E{}", n_dec.max(0) as usize, exp_eng).unwrap()//,
    // }
}

#[allow(unused_macros)]
/// Generates a String similar to output of `dbg` but without printing.  
/// <https://doc.rust-lang.org/src/std/macros.rs.html#340-362>
macro_rules! format_dbg {
    () => {
        format!("[{}:{}]", file!(), line!())
    };
    ($val:expr $(,)?) => {
        format!("[{}:{}] {} = {:#?}",
            file!(),
            line!(),
            stringify!($val),
            $val
        )
    };
    ($($val:expr),+ $(,)?) => {
        ($(format_dbg!($val)),+,)
    };
}

#[cfg(test)]
mod tests {
    // use super::*;
    #[test]
    fn test_2() {
        assert_eq!(2_f64.format_eng(None), String<EDIT_LENGTH>::from("2.00"));
    }
    #[test]
    fn test_pi_div_10() {
        assert_eq!(
            (std::f64::consts::PI / 10.).format_eng(None),
            String<EDIT_LENGTH>::from("314e-3")
        );
    }
    #[test]
    fn test_pi_div_5() {
        assert_eq!(
            (std::f64::consts::PI / 5.).format_eng(Some(4)),
            String<EDIT_LENGTH>::from("628.3e-3")
        );
    }
    #[test]
    fn test_n_pi_div_10() {
        assert_eq!(
            (-std::f64::consts::PI / 10.).format_eng(None),
            String<EDIT_LENGTH>::from("-314e-3")
        );
    }
    #[test]
    fn test_pi_div_100() {
        assert_eq!(
            (std::f64::consts::PI / 10.).format_eng(None),
            String<EDIT_LENGTH>::from("314e-3")
        );
    }
    #[test]
    fn test_pi_div_1000() {
        assert_eq!(
            (std::f64::consts::PI / 10.).format_eng(None),
            String<EDIT_LENGTH>::from("314e-3")
        );
    }
    #[test]
    fn test_pi() {
        assert_eq!(std::f64::consts::PI.format_eng(None), String<EDIT_LENGTH>::from("3.14"));
    }
    #[test]
    fn test_33p333() {
        assert_eq!(33.333_f64.format_eng(Some(7)), String<EDIT_LENGTH>::from("33.33300"));
    }
    #[test]
    fn test_66p666() {
        assert_eq!(66.666_f64.format_eng(None), String<EDIT_LENGTH>::from("66.7"));
    }
    #[test]
    fn test_333p33() {
        assert_eq!(333.33_f64.format_eng(None), String<EDIT_LENGTH>::from("333"));
    }
    #[test]
    fn test_666p66() {
        assert_eq!(666.66_f64.format_eng(None), String<EDIT_LENGTH>::from("667"));
    }
    #[test]
    fn test_3p3333e3() {
        assert_eq!(3.3333e3_f64.format_eng(None), String<EDIT_LENGTH>::from("3.33e3"));
    }
    #[test]
    fn test_6p6666e3() {
        assert_eq!(6.6666e3_f64.format_eng(None), String<EDIT_LENGTH>::from("6.67e3"));
    }
    #[test]
    fn test_33p333e6() {
        assert_eq!(33.333e6_f64.format_eng(None), String<EDIT_LENGTH>::from("33.3e6"));
    }
    #[test]
    fn test_66p666e6() {
        assert_eq!(66.666e6_f64.format_eng(None), String<EDIT_LENGTH>::from("66.7e6"));
    }
    #[test]
    fn test_2pi_5d() {
        assert_eq!(
            (std::f64::consts::PI * 2.).format_eng(Some(5)),
            String<EDIT_LENGTH>::from("6.2832")
        );
    }
    #[test]
    fn test_n2pi_5d() {
        assert_eq!(
            (-std::f64::consts::PI * 2.).format_eng(Some(5)),
            String<EDIT_LENGTH>::from("-6.2832")
        );
    }
    #[test]
    fn test_n2pi_2d() {
        assert_eq!(
            (-std::f64::consts::PI * 2.).format_eng(Some(2)),
            String<EDIT_LENGTH>::from("-6.3")
        );
    }
    #[test]
    fn test_n2pi_e5_2d() {
        assert_eq!(
            (-std::f64::consts::PI * 2. * 10_f64.powi(5)).format_eng(Some(2)),
            String<EDIT_LENGTH>::from("-630e3")
        );
    }
    #[test]
    fn test_2pi_e5_1d() {
        assert_eq!(
            (std::f64::consts::PI * 2. * 10_f64.powi(5)).format_eng(Some(1)),
            String<EDIT_LENGTH>::from("600e3")
        );
    }
    #[test]
    fn test_pi_1d() {
        assert_eq!(
            (std::f64::consts::PI).format_eng(Some(1)),
            String<EDIT_LENGTH>::from("3")
        );
    }
    #[test]
    fn test_zero_5sf() {
        assert_eq!(0_f64.format_eng(Some(5)), String<EDIT_LENGTH>::from("0.0000"));
    }
    #[test]
    fn test_zero() {
        assert_eq!(0_f64.format_eng(None), String<EDIT_LENGTH>::from("0.00"));
    }
    #[test]
    fn test_1_000() {
        assert_eq!(1e3.format_eng(None), String<EDIT_LENGTH>::from("1.00e3"));
    }
    #[test]
    fn test_1div1e6() {
        assert_eq!(1e-6.format_eng(None), String<EDIT_LENGTH>::from("1.00e-6"));
    }
    #[test]
    fn test_1div10_000() {
        assert_eq!(1e-4.format_eng(None), String<EDIT_LENGTH>::from("100e-6"));
    }
    #[test]
    fn test_1div1_000() {
        assert_eq!(0.001.format_eng(None), String<EDIT_LENGTH>::from("1.00e-3"));
    }
    #[test]
    fn test_1div100() {
        assert_eq!(0.010.format_eng(None), String<EDIT_LENGTH>::from("10.0e-3"));
    }
    #[test]
    fn test_1div10() {
        assert_eq!(0.100.format_eng(None), String<EDIT_LENGTH>::from("100e-3"));
    }
    #[test]
    fn test_1() {
        assert_eq!(1.0.format_eng(None), String<EDIT_LENGTH>::from("1.00"));
    }
    #[test]
    fn test_10() {
        assert_eq!(10.0.format_eng(None), String<EDIT_LENGTH>::from("10.0"));
    }

    #[test]
    fn test_one() {
        assert_eq!(1_f64.format_eng(None), String<EDIT_LENGTH>::from("1.00"));
    }

    #[test]
    fn test_pi_5d() {
        assert_eq!(
            std::f64::consts::PI.format_eng(Some(5)),
            String<EDIT_LENGTH>::from("3.1416")
        );
    }
}