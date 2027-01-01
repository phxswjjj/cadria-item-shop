# Cadria Item Shop

所有技術文件請從 [文件索引](docs/index.html) 瀏覽。

Windows 常駐程式。遊戲視窗位於前景時，程式會在視窗外緣顯示邊框，並框出符合工具圖示範本的位置。

圖樣、搜尋範圍與辨識方式詳見 [圖示辨識指南](docs/recognition.html)。

狀態機、情境判斷與 Bot 操作條件詳見 [狀態機與 Bot 規則](docs/state-and-bot.html)。

商舖訂單製作 Bot 的啟動條件與逐步流程詳見 [商舖訂單製作Bot](docs/shop-orders-manufacture-bot.html)。

勢力訂單製作 Bot 的啟動條件與逐步流程詳見 [勢力訂單製作Bot](docs/faction-orders-manufacture-bot.html)。

商舖訂單製作完成 Bot 的點擊條件與冷卻規則詳見 [商舖訂單製作完成 Bot](docs/shop-orders-complete-bot.html)。

勢力訂單製作完成 Bot 的點擊條件與冷卻規則詳見 [勢力訂單製作完成 Bot](docs/faction-orders-complete-bot.html)。

## 遊戲環境

- 分辨率：1600X900
- 窗口化：窗口

## 執行

在 PowerShell 執行 `cargo run --release`。預設比對包含 `Cadria Item Shop` 的視窗標題，忽略大小寫。若遊戲標題不同，指定標題的一部分。

店舖製作 Bot 預設不啟用。啟動時加入 `--enable-shop-manufacture-bot` 才會啟用。

前景視窗檢查、比對範例與 Overlay 顯示條件詳見 [視窗標題比對流程](docs/window-title-matching.html)。

```powershell
cargo run --release -- --title "遊戲視窗標題"
```

```powershell
cargo run --release -- --enable-shop-manufacture-bot
```

也可以同時指定視窗標題與啟用參數。

```powershell
cargo run --release -- --title "遊戲視窗標題" --enable-shop-manufacture-bot
```

- 按 F12 結束程式。
- 開啟 Caps Lock 時暫停並隱藏邊框。關閉後恢復。
- 切換到其他視窗時隱藏邊框。

程式會定期搜尋 `assets/` 中的圖示範本，並以青色框標記符合的位置。空欄位統一標為 `作業欄(空)`。其他標記包含 `作業欄(完成)`、`道具-欺詐懷錶`、`收取資源`、`收資源(展開)` 與 `收資源(關閉)`。遊戲更新圖示或使用未涵蓋的縮放比例時，辨識可能失敗。

完成狀態使用提供的「完成！」文字圖樣，標記範圍為文字圖樣。若其他介面使用相同圖樣，也可能被辨識為完成狀態。收取資源會比對箱子與文字，搜尋整個遊戲視窗。

一般作業欄的空欄位與完成狀態分開搜尋。完成狀態只搜尋遊戲視窗底部 30%，每 100 毫秒嘗試搜尋一次。

資源圖示只在遊戲視窗右上方搜尋。搜尋區域為視窗寬高的 35%，每邊至少 256 像素，且不超出視窗。空作業欄每 100 毫秒額外搜尋視窗底部 30%，每 500 毫秒搜尋整個視窗。重疊結果只顯示一次。找到作業欄後，程式會在每次事件迴圈檢查原位置，圖示消失時移除標記。事件迴圈間隔約 25 毫秒，實際時間另含畫面擷取與處理。

建議使用視窗或無邊框視窗模式。獨佔全螢幕模式可能無法顯示外部邊框。

程式啟動時會讀取 Windows 執行緒的 Caps Lock 狀態，之後追蹤按鍵切換。若啟動時已開啟 Caps Lock 且暫停狀態不符，先關閉 Caps Lock，再重新啟動程式。

## 驗證

```powershell
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

使用合成畫面檢查資源圖示辨識與耗時。

```powershell
cargo run --release --example recognition_bench
cargo run --release --example resource_roi_bench
cargo run --release --example work_bar_bench -- --roi
cargo run --release --example badge_bench
```

輸出包含每次搜尋的耗時、正確辨識數與誤判數。合成測試無法取代遊戲畫面的驗證。
