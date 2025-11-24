use reqwest::Client;
use serde::Deserialize;
use std::error::Error;

// --- AYARLAR ---
const BASE_URL: &str = "https://fapi.binance.com";
const TIMEFRAME: &str = "5m";
const LOOKBACK_CANDLES: usize = 5;

fn get_target_symbols() -> Vec<&'static str> {
    vec![
        "BTCUSDT",
        "ETHUSDT",
        "SUIUSDT",
        "SOLUSDT",
        "AAVEUSDT",
        "AVAXUSDT",
        "1000PEPEUSDT",
        "WIFUSDT",
        "TRUMPUSDT",
        "DOGEUSDT",
        "XRPUSDT",
        "BNBUSDT",
        "LINKUSDT",
        "NEARUSDT",
        "ENAUSDT",
    ]
}
// ----------------

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct KlineRaw(
    i64,    // 0: Open Time
    String, // 1: Open
    String, // 2: High
    String, // 3: Low
    String, // 4: Close
    String, // 5: Volume (Kullanmıyoruz ama veri sırasında var)
    i64,    // 6: Close Time
    String, // 7: Quote Asset Volume
    i64,    // 8: Number of trades
    String, // 9: Taker buy base asset volume
    String, // 10: Taker buy quote asset volume
    String, // 11: Ignore
);

#[derive(Debug)]
struct Candle {
    open: f64,
    high: f64,
    low: f64,
    close: f64,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let client = Client::new();
    let symbols = get_target_symbols();

    println!("--- Binance Futures Marubozu Tarayıcısı ---");
    println!(
        "Zaman Dilimi: {}, Geriye Dönük: {} Mum\n",
        TIMEFRAME, LOOKBACK_CANDLES
    );

    for symbol in symbols {
        match fetch_candles(&client, symbol).await {
            Ok(candles) => {
                analyze_candles(symbol, &candles);
            }
            Err(e) => {
                eprintln!("HATA [{}]: {}", symbol, e);
            }
        }
    }

    println!("\n--- Tarama Bitti ---");
    Ok(())
}

async fn fetch_candles(client: &Client, symbol: &str) -> Result<Vec<Candle>, Box<dyn Error>> {
    let url = format!("{}/fapi/v1/klines", BASE_URL);
    let limit = LOOKBACK_CANDLES + 2;

    let params = [
        ("symbol", symbol),
        ("interval", TIMEFRAME),
        ("limit", &limit.to_string()),
    ];

    let response = client.get(&url).query(&params).send().await?;

    if !response.status().is_success() {
        return Err(format!("API Hatası: {}", response.status()).into());
    }

    let raw_klines: Vec<KlineRaw> = response.json().await?;

    let candles: Vec<Candle> = raw_klines
        .into_iter()
        .map(|k| Candle {
            open: k.1.parse().unwrap_or(0.0),
            high: k.2.parse().unwrap_or(0.0),
            low: k.3.parse().unwrap_or(0.0),
            close: k.4.parse().unwrap_or(0.0),
        })
        .collect();

    Ok(candles)
}

fn analyze_candles(symbol: &str, candles: &[Candle]) {
    let total_candles = candles.len();
    let start_index = if total_candles > LOOKBACK_CANDLES {
        total_candles - LOOKBACK_CANDLES
    } else {
        0
    };

    for i in start_index..total_candles {
        let c = &candles[i];

        // Marubozu Kontrolü
        let is_bullish = (c.open - c.low).abs() < std::f64::EPSILON * 1000.0 && c.close > c.open;
        let is_bearish = (c.open - c.high).abs() < std::f64::EPSILON * 1000.0 && c.close < c.open;

        if is_bullish || is_bearish {
            let mum_farki = (total_candles - 1) - i;

            let durum_text = if mum_farki == 0 {
                "Şu anki mum (Aktif)".to_string()
            } else {
                format!("{} mum önce (Kapandı)", mum_farki)
            };

            let direction = if is_bullish {
                "BULLISH (Yükseliş)"
            } else {
                "BEARISH (Düşüş)"
            };

            println!(
                "BULUNDU! [{}] -> {}\n  Durum  : {}\n  Açılış : {:.8}\n  Kapanış: {:.8}\n  Dip    : {:.8}\n  Tepe   : {:.8}\n--------------------------------------",
                symbol, direction, durum_text, c.open, c.close, c.low, c.high
            );
        }
    }
}
