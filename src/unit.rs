/// System-internal unit constant. Always 1.
pub const SYSTEM_UNIT: i64 = 1;
/// How many millimeters one system unit equals. Default: 1 system unit = 1 mm.
pub const MM_PER_SYSTEM_UNIT: f64 = 1.0;
/// Real-world scale units, from millimeter to light-year.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicalUnit {
    Millimeter,       // mm
    Centimeter,       // cm
    Decimeter,        // dm
    Meter,            // m
    Decameter,        // dam
    Hectometer,       // hm
    Kilometer,        // km
    AstronomicalUnit, // AU
    LightYear,        // ly
}
/// Convert system units to the given physical unit.
pub fn to_physical(system_units: f64, to: PhysicalUnit) -> f64 {
    let mm = system_units * MM_PER_SYSTEM_UNIT;
    from_millimeter(mm, to)
}
/// Convert a value in the given physical unit to system units.
pub fn from_physical(value: f64, from: PhysicalUnit) -> f64 {
    let mm = to_millimeter(value, from);
    mm / MM_PER_SYSTEM_UNIT
}
/// Convert a value between two physical units.
pub fn convert(value: f64, from: PhysicalUnit, to: PhysicalUnit) -> f64 {
    from_millimeter(to_millimeter(value, from), to)
}
fn to_millimeter(value: f64, unit: PhysicalUnit) -> f64 {
    match unit {
        PhysicalUnit::Millimeter => value,
        PhysicalUnit::Centimeter => value * 10.0,
        PhysicalUnit::Decimeter => value * 100.0,
        PhysicalUnit::Meter => value * 1_000.0,
        PhysicalUnit::Decameter => value * 10_000.0,
        PhysicalUnit::Hectometer => value * 100_000.0,
        PhysicalUnit::Kilometer => value * 1_000_000.0,
        PhysicalUnit::AstronomicalUnit => value * 149_597_870_700_000.0,
        PhysicalUnit::LightYear => value * 9_460_730_472_580_800_000_000.0,
    }
}
fn from_millimeter(value: f64, unit: PhysicalUnit) -> f64 {
    match unit {
        PhysicalUnit::Millimeter => value,
        PhysicalUnit::Centimeter => value / 10.0,
        PhysicalUnit::Decimeter => value / 100.0,
        PhysicalUnit::Meter => value / 1_000.0,
        PhysicalUnit::Decameter => value / 10_000.0,
        PhysicalUnit::Hectometer => value / 100_000.0,
        PhysicalUnit::Kilometer => value / 1_000_000.0,
        PhysicalUnit::AstronomicalUnit => value / 149_597_870_700_000.0,
        PhysicalUnit::LightYear => value / 9_460_730_472_580_800_000_000.0,
    }
}
