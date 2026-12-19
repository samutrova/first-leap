use crate::telemetry::telemetry_data::Telemetry;

#[derive(Clone, Copy)]
pub struct Packet<'a> {
    pub data: &'a [u8],
    pub rssi_dbm: i16,
    pub lqi: u8,
}
unsafe impl bytemuck::Zeroable for Packet<'_> {}
unsafe impl bytemuck::AnyBitPattern for Packet<'static> {}

impl<'a> Packet<'a> {
    pub fn from_bytes(&self) -> Option<Telemetry> {
        match Telemetry::from_bytes(self.data) {
            Ok(telemetry) => Some(telemetry),
            Err(_) => None,
        }
    }
}
