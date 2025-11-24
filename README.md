# Binance Futures Marubozu Scanner

![Rust](https://img.shields.io/badge/built_with-Rust-dca282.svg)
![Binance](https://img.shields.io/badge/API-Binance_Futures-FCD535.svg)
![License](https://img.shields.io/badge/license-MIT-blue.svg)

**Binance Futures Marubozu Scanner** is a high-performance cryptocurrency scanner tool developed in **Rust**. It detects "Marubozu" candlestick patterns in real-time on the Binance Perpetual Futures market.

---

## 🇺🇸 English

### 🚀 Features

- **Real-time Scanning:** Fetches market data for multiple pairs concurrently.
- **Customizable:** Easily configure timeframes (e.g., 15m, 1h) and lookback periods via the source code.
- **Deep Analysis:** Reports exactly how many candles ago the pattern occurred and lists detailed price data (Open, Close, High, Low).
- **Futures Market:** Connects directly to Binance `fapi` (Futures API).

## 🇹🇷 Türkçe

Binance Vadeli İşlemler Marubozu Tarayıcısı, Rust programlama dili ile geliştirilmiş yüksek performanslı bir analiz aracıdır. Binance Vadeli İşlemler (Futures) piyasasındaki kripto paraları tarayarak "Marubozu" mum formasyonlarını tespit eder.

### 🚀 Özellikler

- **Eş Zamanlı Tarama:** Birden fazla parite için piyasa verilerini eş zamanlı olarak getirir.
- **Özelleştirilebilir:** Kaynak kodu aracılığıyla zaman dilimlerini (örneğin 15 dk, 1 saat) ve geriye dönük periyotları kolayca yapılandırın.
- **Derin Analiz:** Desenin tam olarak kaç mum önce oluştuğunu bildirir ve ayrıntılı fiyat verilerini (Açılış, Kapanış, En Yüksek, En Düşük) listeler.
- **Vadeli İşlem Piyasası:** Binance `fapi` (Vadeli İşlem API'si)'ne doğrudan bağlanır.