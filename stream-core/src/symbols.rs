use std::collections::HashMap;

/// Normalize "btc-usd", "BTCUSD", "XBT/USD" -> "BTC/USD".
pub struct SymbolMap {
    aliases: HashMap<String, String>,
}
impl SymbolMap {
    pub fn new() -> Self { Self { aliases: HashMap::new() } }
    pub fn insert_alias(&mut self, alias: &str, norm: &str) {
        self.aliases.insert(alias.to_uppercase(), norm.to_string());
    }
    pub fn normalize(&self, s: &str) -> String {
        let k = s.replace('-', "/").to_uppercase();
        self.aliases.get(&k).cloned().unwrap_or(k)
    }
}
