use std::{
    fs::{self, File},
    io::{self, Write},
};

const FILE_PATH: &str = "../telemetry.csv";

pub struct FileWrite {
    file: File,
}

impl FileWrite {
    pub fn new() -> Result<Self, io::Error> {
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .read(true)
            .open(FILE_PATH)?;
        writeln!(
            file,
            "acceleration_x,acceleration_y,acceleration_z,angular_velocity_x,angular_velocity_y,angular_velocity_z,g_force_x,g_force_y,g_force_z,altitude,pressure,qfe,temperature"
        )?;
        Ok(Self { file })
    }

    pub fn write_file(&mut self, content: &str) -> Result<(), io::Error> {
        writeln!(self.file, "{}", content)
    }
}
