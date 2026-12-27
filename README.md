# Cadria Item Shop

Windows 常駐程式。遊戲視窗位於前景時，程式會在視窗外緣顯示邊框。

## 執行

在 PowerShell 執行 `cargo run`。預設比對包含 `Cadria` 的視窗標題，忽略大小寫。若遊戲標題不同，指定標題的一部分。

```powershell
cargo run -- --title "遊戲視窗標題"
```

- 按 F12 結束程式。
- 開啟 Caps Lock 時暫停並隱藏邊框。關閉後恢復。
- 切換到其他視窗時隱藏邊框。

建議使用視窗或無邊框視窗模式。獨佔全螢幕模式可能無法顯示外部邊框。

程式啟動時會讀取 Windows 執行緒的 Caps Lock 狀態，之後追蹤按鍵切換。若啟動時已開啟 Caps Lock 且暫停狀態不符，先關閉 Caps Lock，再重新啟動程式。

## 驗證

```powershell
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```
