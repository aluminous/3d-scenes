//! The maths functions of the port as a WebAssembly file, for the original to build the same city: some houses turn the
//! other way when a last digit differs, and it does from one browser to the next.

macro_rules! same {
    ($($name:ident($($x:ident),+)),+ $(,)?) => {
        $(
            #[export_name = concat!("same_", stringify!($name))]
            pub extern "C" fn $name($($x: f64),+) -> f64 {
                libm::$name($($x),+)
            }
        )+
    };
}
same!(sin(x), cos(x), tan(x), acos(x), atan2(y, x), exp(x), log(x), pow(x, y));
