use crate::services::alarm::Alarm;
use anyhow::Result;
use sled::Db;
use uuid::Uuid;

pub struct AlarmStore {
    db: Db,
}

impl AlarmStore {
    pub fn new() -> Result<Self> {
        Ok(Self {
            db: sled::open("irona_alarms")?,
        })
    }

    pub fn save(&self, alarm: &Alarm) -> Result<()> {
        let key = alarm.id.as_bytes();
        let value = serde_json::to_vec(alarm)?;
        self.db.insert(key, value)?;
        self.db.flush()?;
        Ok(())
    }

    pub fn load_all(&self) -> Result<Vec<Alarm>> {
        let mut alarms = Vec::new();
        for item in self.db.iter() {
            let (_, val) = item?;
            let alarm: Alarm = serde_json::from_slice(&val)?;
            alarms.push(alarm);
        }
        Ok(alarms)
    }

    pub fn remove(&self, id: Uuid) -> Result<()> {
        self.db.remove(id.as_bytes())?;
        self.db.flush()?;
        Ok(())
    }
}
