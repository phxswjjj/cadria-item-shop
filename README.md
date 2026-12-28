# Cadria Item Shop

Windows 常駐程式。遊戲視窗位於前景時，程式會在視窗外緣顯示邊框，並框出符合工具圖示範本的位置。

## 執行

在 PowerShell 執行 `cargo run --release`。預設比對包含 `Cadria` 的視窗標題，忽略大小寫。若遊戲標題不同，指定標題的一部分。

```powershell
cargo run --release -- --title "遊戲視窗標題"
```

- 按 F12 結束程式。
- 開啟 Caps Lock 時暫停並隱藏邊框。關閉後恢復。
- 切換到其他視窗時隱藏邊框。

程式會定期搜尋 `assets/` 中的圖示範本，並以青色框標記符合的位置。標記旁會顯示對應名稱 `tool-icon.png`、`收資源(展開)` 或 `收資源(關閉)`。遊戲更新圖示或使用未涵蓋的縮放比例時，辨識可能失敗。

資源圖示只在遊戲視窗右上方搜尋。搜尋區域為視窗寬高的 35%，每邊至少 256 像素，且不超出視窗。找到圖示後，程式會在每次事件迴圈檢查箭頭變化。新位置每 100 毫秒搜尋一次。工具圖示仍在整個視窗搜尋。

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
```

輸出包含每次搜尋的耗時、正確辨識數與誤判數。合成測試無法取代遊戲畫面的驗證。
