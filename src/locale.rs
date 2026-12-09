use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct Fixture {
    gross_m2: i64,
    sellable_m2: i64,
    sale_kurus_per_sellable_m2: i64,
    core_kurus_per_gross_m2: i64,
    allowance_kurus: i64,
    as_of: String,
}

#[derive(Serialize)]
pub struct TeachingResult {
    pub as_of: String,
    pub gross_m2: i64,
    pub sellable_m2: i64,
    pub sale_rate: String,
    pub core_cost: String,
    pub allowance: String,
    pub revenue: String,
    pub residual: String,
    pub sensitivity_residual: String,
    pub break_even_rate: String,
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())
}

/// Accept plain whole lira or Turkish decimal input, with grouping only alongside a decimal comma.
pub fn parse_kurus(input: &str) -> Result<i64, &'static str> {
    const ERROR: &str = "Use Turkish notation such as 30000,00 or 30.000,00.";
    let input = input.trim();
    let (negative, absolute) = input
        .strip_prefix('-')
        .map_or((false, input), |s| (true, s));
    let absolute = absolute.strip_prefix('₺').unwrap_or(absolute);
    let (whole, cent) = match absolute.split_once(',') {
        Some((whole, cents)) if digits(cents) && cents.len() <= 2 => {
            let cent = cents.parse::<i64>().map_err(|_| ERROR)?;
            (whole, if cents.len() == 1 { cent * 10 } else { cent })
        }
        Some(_) => return Err(ERROR),
        None if !absolute.contains('.') => (absolute, 0),
        None => return Err(ERROR),
    };
    let mut groups = whole.split('.');
    let first = groups.next().unwrap_or("");
    if !digits(first)
        || (whole.contains('.') && (first.len() > 3 || first.starts_with('0')))
        || !groups.all(|g| g.len() == 3 && digits(g))
    {
        return Err(ERROR);
    }
    let magnitude = whole.replace('.', "").parse::<i128>().map_err(|_| ERROR)?;
    let minor = magnitude
        .checked_mul(100)
        .and_then(|n| n.checked_add(cent.into()))
        .ok_or(ERROR)?;
    i64::try_from(if negative { -minor } else { minor }).map_err(|_| ERROR)
}

pub fn grouped_integer(digits: &str) -> String {
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

fn money(amount: i64) -> String {
    let magnitude = amount.unsigned_abs();
    let grouped = grouped_integer(&(magnitude / 100).to_string());
    let sign = if amount < 0 { "-" } else { "" };
    format!("{sign}₺{grouped},{:02}", magnitude % 100)
}

pub fn teaching_fixture(sale_input: Option<&str>) -> Result<TeachingResult, &'static str> {
    let fixture: Fixture = serde_json::from_str(include_str!("../assets/feasibility_k1.json"))
        .expect("The checked classroom fixture is bundled");
    let sale_rate = sale_input
        .map(parse_kurus)
        .transpose()?
        .unwrap_or(fixture.sale_kurus_per_sellable_m2);
    if sale_rate < 0 {
        return Err("The sale rate must be zero or positive.");
    }
    let revenue = fixture
        .sellable_m2
        .checked_mul(sale_rate)
        .ok_or("The rate exceeds the supported range.")?;
    let core = fixture.gross_m2 * fixture.core_kurus_per_gross_m2;
    let fixed_cost = core + fixture.allowance_kurus;
    let reduced_revenue = (fixture.sellable_m2 - 100) * sale_rate;
    // Inputs are nonnegative. Round the displayed break-even rate once, to nearest kuruş.
    let break_even = (fixed_cost + fixture.sellable_m2 / 2) / fixture.sellable_m2;
    Ok(TeachingResult {
        as_of: fixture.as_of,
        gross_m2: fixture.gross_m2,
        sellable_m2: fixture.sellable_m2,
        sale_rate: money(sale_rate),
        core_cost: money(core),
        allowance: money(fixture.allowance_kurus),
        revenue: money(revenue),
        residual: money(revenue - fixed_cost),
        sensitivity_residual: money(reduced_revenue - fixed_cost),
        break_even_rate: money(break_even),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turkish_amounts_round_trip_to_the_kurus() {
        for amount in [i64::MIN, -100001, -1, 0, 1, 1900000000, i64::MAX] {
            assert_eq!(parse_kurus(&money(amount)), Ok(amount));
        }
        assert_eq!(parse_kurus("30.000,5"), Ok(3000050));
        for invalid in [
            "1.234", "12.34,00", "5,123", "1,000.00", "₺-1,00", "2e2", "2 000", "",
        ] {
            assert!(parse_kurus(invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn dated_k1_and_sensitivity_have_fixed_bases() {
        let result = teaching_fixture(None).unwrap();
        assert_eq!((result.gross_m2, result.sellable_m2), (3000, 2400));
        assert_eq!(result.revenue, "₺72.000.000,00");
        assert_eq!(result.core_cost, "₺45.000.000,00");
        assert_eq!(result.allowance, "₺8.000.000,00");
        assert_eq!(result.residual, "₺19.000.000,00");
        assert_eq!(result.sensitivity_residual, "₺16.000.000,00");
        assert_eq!(result.break_even_rate, "₺22.083,33");
        assert_eq!(
            teaching_fixture(Some("0")).unwrap().residual,
            "-₺53.000.000,00"
        );
        assert!(teaching_fixture(Some("-1,00")).is_err());
    }
}
