pub mod device;
pub mod device_type;
pub mod measurement;
pub mod measurement_type;
pub mod metadata;
pub mod metric;
pub mod pulse;
pub mod sensor;
pub mod snapshot;
pub mod unit;
pub mod value;

pub trait AsWritable {
    type Writable;
    fn as_writable(&self) -> Self::Writable;
}
