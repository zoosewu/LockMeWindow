# Window Warden

[English](README.md) | 繁體中文

給玩家與常切換程式的人用的 Windows 小工具：應用程式在前景時把游標限制在它裡面，切到背景時把它靜音。

**平台：** Windows 10/11 x64，免安裝。

Window Warden 不需要系統管理員權限，設定的應用程式以系統管理員身分執行時也一樣。介面有英文與繁體中文，預設跟隨 Windows 的顯示語言。

<a href="https://slint.dev"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-dark.svg"><img alt="#MadeWithSlint" src="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg" height="60"></picture></a>

## 下載

從[最新版本](https://github.com/zoosewu/LockMeWindow/releases/latest)下載 `window-warden.exe` 直接執行，不需要安裝。要核對檔案，把下面指令的輸出和同一個版本的 `window-warden.exe.sha256` 比對：

```powershell
(Get-FileHash .\window-warden.exe -Algorithm SHA256).Hash
```

## 使用方式

1. 執行 `window-warden.exe`。
2. 在 **應用程式** 分頁按 **新增…**，選一個執行中的應用程式，或輸入它的位置或執行檔名稱。執行中的應用程式依產品名稱列出，附圖示與執行檔名；在搜尋框輸入名稱或檔名可以篩選，用方向鍵移動、按 Enter 選第一筆。選了應用程式後，如果你沒有自己填顯示名稱，會自動帶入產品名稱。接著選要做的事，可以一項、兩項或都不選：
   - **鎖定游標**：應用程式在前景時，游標只能在 **應用程式視窗** 或 **應用程式所在螢幕** 內移動；選 **不鎖定** 則不限制。
   - **在背景時靜音**：其他視窗在前景時把它靜音，回到前景時恢復聲音。你自己在音量混音程式設定的靜音不會被動到。

   最後按 **儲存**。按 **重新整理** 可以重新掃描執行中的應用程式。

   想直接指視窗的話，按住 **拖曳選取**，拖到那個視窗上再放開。拖曳時 WindowWarden 會退到其他視窗後面，滑鼠下的視窗會加上外框；按 Esc 或滑鼠右鍵取消。
3. 選一筆後可以 **編輯…** 或 **移除**，連按兩下也能編輯。兩者都會先確認。
4. 在 **設定** 分頁：
   - 勾選 **開機時啟動**，登入時讓 Window Warden 在系統匣啟動。
   - **語言** 可以跟隨系統，或固定用英文、繁體中文。
   - 按 **變更…** 把設定放到其他資料夾，按 **還原預設值** 回到 `%APPDATA%\WindowWarden`。選的資料夾已經有設定時，可以載入它，或用目前的設定覆寫。
   - 按 **匯出…** 把所有設定存成 JSON 檔，按 **匯入…** 用 JSON 檔取代所有設定。

設定會立即存到設定資料夾的 `settings.json`。Window Warden 執行時系統匣圖示會一直在；把視窗最小化或關閉只是隱藏，左鍵按系統匣圖示可以叫回視窗，右鍵選 **結束** 會解除游標鎖定並離開。

Window Warden 啟動 1 分鐘後檢查一次新版本，之後每天一次。新的次版或主版會在視窗右下角浮出橫幅：**版本說明**、**略過此版本**（直到下一個次版前都不再提示）、**更新** 或 **稍後**。只有修補版時只在 **關於** 分頁顯示；關於分頁也有 **檢查更新**、**自動檢查更新**、版本說明、原始碼、回報問題的連結，以及作者的其他專案。按 **更新** 會下載新的 `window-warden.exe` 並顯示進度，驗證簽章與 SHA-256，按 **立即重新啟動** 或結束程式時換上新版，設定都會保留。不會跳出任何視窗，自動檢查失敗時只會下次再試。檢查只從 GitHub 讀一個檔案，不送出任何關於你的資料。

同一時間只能執行一個。再執行一次會把系統匣裡的視窗叫回來。

如果 Window Warden 在靜音某個應用程式時意外結束，下次啟動時會恢復那個應用程式的聲音。

## 建置

```powershell
cargo build --release
```

執行檔在 `target\release\window-warden.exe`。

介面文字在 `ui/*.slint` 以 `@tr` 標記，繁體中文翻譯在 `lang/zh-TW/LC_MESSAGES/window-warden.po`，會打包進執行檔。列出所有文字：

```powershell
slint-tr-extractor --no-default-translation-context -o window-warden.pot ui/app.slint ui/about.slint ui/tray.slint
```

## 授權

本專案以 [MIT 授權](LICENSE)釋出。Window Warden fork 自 [TKHuang/LockMeWindow](https://github.com/TKHuang/LockMeWindow)，並以 Rust 重寫 [AutoCursorLock](https://github.com/James-LG/AutoCursorLock)，兩者都依其 MIT 授權使用。
