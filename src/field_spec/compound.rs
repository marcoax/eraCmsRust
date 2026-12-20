#[derive(Clone, Copy)]
pub struct DateRange {
    pub(super) start: &'static str,
    pub(super) end: &'static str,
}

impl DateRange {
    pub const fn new() -> Self {
        Self {
            start: "date_start",
            end: "date_end",
        }
    }

    pub const fn start_key(self, start: &'static str) -> Self {
        Self { start, ..self }
    }

    pub const fn end_key(self, end: &'static str) -> Self {
        Self { end, ..self }
    }
}

impl Default for DateRange {
    fn default() -> Self {
        Self::new()
    }
}

#[macro_export]
macro_rules! date_range {
    ($prefix:literal) => {
        $crate::field_spec::DateRange::new()
            .start_key(concat!($prefix, "_date_start"))
            .end_key(concat!($prefix, "_date_end"))
    };
}

#[derive(Clone, Copy)]
pub struct Coordinates {
    pub(super) lat: &'static str,
    pub(super) lng: &'static str,
}

impl Coordinates {
    pub const fn new() -> Self {
        Self { lat: "lat", lng: "lng" }
    }

    pub const fn lat_key(self, lat: &'static str) -> Self {
        Self { lat, ..self }
    }

    pub const fn lng_key(self, lng: &'static str) -> Self {
        Self { lng, ..self }
    }
}

impl Default for Coordinates {
    fn default() -> Self {
        Self::new()
    }
}

#[macro_export]
macro_rules! coordinates {
    ($prefix:literal) => {
        $crate::field_spec::Coordinates::new()
            .lat_key(concat!($prefix, "_lat"))
            .lng_key(concat!($prefix, "_lng"))
    };
}
