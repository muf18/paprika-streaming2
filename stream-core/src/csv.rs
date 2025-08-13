use std::{fs::{File, OpenOptions}, io::Write, path::PathBuf};
use time::OffsetDateTime;
use parking_lot::Mutex;
use std::collections::HashMap;

pub struct CsvWriter {
    enabled: parking_lot::RwLock<bool>,
    files: Mutex<HashMap<String, File>>,
    dir: PathBuf,
}
impl CsvWriter {
    pub fn new(dir: PathBuf, enabled: bool) -> Self {
        std::fs::create_dir_all(&dir).ok();
        Self { enabled: parking_lot::RwLock::new(enabled), files: Mutex::new(HashMap::new()), dir }
    }
    pub fn set_enabled(&self, on: bool) { *self.enabled.write() = on; }
    fn file_for(&self, symbol: &str) -> std::io::Result<File> {
        let day = OffsetDateTime::now_utc().date();
        let name = format!("{}_{}.csv", symbol.replace('/','-'), day);
        let path = self.dir.join(name);
        let mut guard = self.files.lock();
        if let Some(f) = guard.get(&symbol.to_string()) { return Ok(f.try_clone()?); }
        let newf = OpenOptions::new().create(true).append(true).open(&path)?;
        if newf.metadata()?.len() == 0 {
            writeln!(&newf, "symbol,venue,sequence,timestamp,price,size,bid,ask,vwap,cum_volume,timeframe")?;
        }
        guard.insert(symbol.to_string(), newf.try_clone()?);
        Ok(newf)
    }
    pub fn write(&self, pu: &proto::paprika::stream::PriceUpdate) -> std::io::Result<()> {
        if !*self.enabled.read() { return Ok(()); }
        let mut f = self.file_for(&pu.symbol)?;
        writeln!(f, "{},{},{},{},{},{},{},{},{},{},{}",
            pu.symbol, pu.venue, pu.sequence_number, pu.server_time,
            pu.price, pu.size, pu.best_bid, pu.best_ask, pu.vwap, pu.cum_volume, pu.timeframe)
    }
}
