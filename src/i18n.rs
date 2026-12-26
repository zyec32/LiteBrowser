//! A session uses one language, including background workers and WebView2.
//! Use the original Traditional Chinese text as the lookup key and fallback.
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "en")]
    English,
    #[serde(rename = "ru")]
    Russian,
    #[default]
    #[serde(rename = "zh-TW", other)]
    TraditionalChinese,
}

impl Language {
    pub fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Russian => "ru",
            Self::TraditionalChinese => "zh-TW",
        }
    }

    pub fn from_tag(tag: &str) -> Self {
        match tag {
            "en" => Self::English,
            "ru" => Self::Russian,
            _ => Self::TraditionalChinese,
        }
    }
}

static LANGUAGE: OnceLock<Language> = OnceLock::new();

pub fn init(language: Language) {
    let _ = LANGUAGE.set(language);
}

pub fn current() -> Language {
    LANGUAGE.get().copied().unwrap_or_default()
}

// Keep format strings literal so Rust checks substitutions in all three languages.
macro_rules! localized_format {
    ($zh:literal, $en:literal, $ru:literal $(, $arg:expr)* $(,)?) => {{
        use $crate::i18n::Language;
        match $crate::i18n::current() {
            Language::English => format!($en $(, $arg)*),
            Language::Russian => format!($ru $(, $arg)*),
            Language::TraditionalChinese => format!($zh $(, $arg)*),
        }
    }};
}

pub fn tr(key: &str) -> &str {
    translate(current(), key)
}

fn translate(language: Language, key: &str) -> &str {
    let (en, ru) = match key {
        "# 每行一個要封鎖的網域，例如：\n# ads.example.com\n# 也接受 hosts 檔格式：0.0.0.0 ads.example.com\n" => ("# One domain per line, for example\n# ads.example.com\n# Hosts file syntax also works: 0.0.0.0 ads.example.com\n", "# По одному домену в строке, например\n# ads.example.com\n# Подходит и формат hosts: 0.0.0.0 ads.example.com\n"),
        "書籤" => ("Bookmarks", "Закладки"),
        "歷史紀錄" => ("History", "История"),
        "擴充功能" => ("Extensions", "Расширения"),
        "設定" => ("Settings", "Настройки"),
        "從其他瀏覽器匯入" => ("Import from another browser", "Импорт из другого браузера"),
        "密碼" => ("Passwords", "Пароли"),
        "擴充功能還不能用：WebView2 尚未就緒，或 WebView2 Runtime 版本太舊。請稍候再試。" => ("Extensions are unavailable. WebView2 is still starting or the runtime is too old. Try again later.", "Расширения недоступны. WebView2 ещё запускается или его версия устарела. Повторите попытку позже."),
        "無痕分頁" => ("Incognito tab", "Вкладка инкогнито"),
        "新分頁" => ("New tab", "Новая вкладка"),
        "無法向 Windows 登記為瀏覽器" => ("Could not register the browser with Windows", "Не удалось зарегистрировать браузер в Windows"),
        "無痕分頁：不會留下 Cookie、歷史紀錄或快取" => ("Incognito tab — cookies, history and cache will be cleared", "Инкогнито — файлы cookie, история и кеш не сохраняются"),
        "已加入書籤" => ("Bookmark added", "Закладка добавлена"),
        "已移除書籤" => ("Bookmark removed", "Закладка удалена"),
        "這個分頁不能顯示下載清單，已開啟下載資料夾" => ("This tab cannot show downloads. Opened the Downloads folder instead.", "Список загрузок здесь недоступен. Открыта папка загрузок."),
        "下載清單要在網頁分頁中開啟" => ("Open a web page to view downloads", "Для просмотра загрузок откройте веб-страницу"),
        "WebView2 環境已關閉" => ("The WebView2 environment has closed", "Среда WebView2 закрыта"),
        "分頁的網頁程序結束了，已重新載入" => ("The page process stopped. The tab was reloaded.", "Процесс страницы завершился. Вкладка перезагружена."),
        "WebView2 已重新啟動" => ("WebView2 restarted", "WebView2 перезапущен"),
        "設定無法寫入檔案" => ("Could not save settings to disk", "Не удалось записать настройки в файл"),
        "設定已儲存；GPU／廣告封鎖／MCP 的變更在重新啟動後生效" => ("Settings saved. Restart to apply changes.", "Настройки сохранены. Изменения вступят в силу после перезапуска."),
        "設定已儲存" => ("Settings saved", "Настройки сохранены"),
        "擴充功能資料夾裡沒有可安裝的擴充功能（需要含 manifest.json 的資料夾）。" => ("No installable extensions found. Each folder must contain manifest.json.", "Нет доступных для установки расширений. В каждой папке нужен файл manifest.json."),
        "安裝中…" => ("Installing…", "Установка…"),
        "目前沒有安裝擴充功能。" => ("No extensions installed.", "Нет установленных расширений."),
        "正在檢查…" => ("Checking…", "Проверка…"),
        "已是最新版本" => ("Up to date", "Установлена последняя версия"),
        "釋放分頁" => ("Discard tab", "Выгрузить вкладку"),
        "釋放分頁（有未送出的輸入）" => ("Discard tab (unsent input)", "Выгрузить вкладку (есть несохранённые данные)"),
        "取消釘選" => ("Unpin tab", "Открепить вкладку"),
        "釘選分頁" => ("Pin tab", "Закрепить вкладку"),
        "複製分頁" => ("Duplicate tab", "Дублировать вкладку"),
        "開新無痕分頁" => ("New incognito tab", "Новая вкладка инкогнито"),
        "重新載入" => ("Reload", "Обновить"),
        "取消分頁靜音" => ("Unmute tab", "Включить звук на вкладке"),
        "將分頁靜音" => ("Mute tab", "Отключить звук на вкладке"),
        "往左移" => ("Move left", "Переместить влево"),
        "往右移" => ("Move right", "Переместить вправо"),
        "關閉分頁" => ("Close tab", "Закрыть вкладку"),
        "關閉其他分頁" => ("Close other tabs", "Закрыть другие вкладки"),
        "關閉右側分頁" => ("Close tabs to the right", "Закрыть вкладки справа"),
        "重新開啟關閉的分頁" => ("Reopen closed tab", "Открыть закрытую вкладку"),
        "開啟" => ("Open", "Открыть"),
        "在新分頁中開啟" => ("Open in new tab", "Открыть в новой вкладке"),
        "編輯…" => ("Edit…", "Изменить…"),
        "刪除" => ("Delete", "Удалить"),
        "書籤列依名稱排序" => ("Sort bookmarks bar by name", "Сортировать панель закладок по имени"),
        "請先勾選至少一個設定檔。" => ("Select at least one profile first.", "Сначала выберите хотя бы один профиль."),
        "無法讀取密碼資料庫，請稍後再試。" => ("Cannot read the password database. Try again later.", "Не удалось прочитать базу паролей. Повторите попытку позже."),
        "（無法解密）" => ("(cannot decrypt)", "(не удалось расшифровать)"),
        "已複製密碼" => ("Password copied", "Пароль скопирован"),
        "無法存取剪貼簿，請再試一次" => ("Cannot access the clipboard. Try again.", "Буфер обмена недоступен. Повторите попытку."),
        "無法解密這個密碼" => ("Cannot decrypt this password", "Не удалось расшифровать пароль"),
        "請先開啟網頁再使用開發人員工具" => ("Open a web page before using developer tools", "Сначала откройте веб-страницу для инструментов разработчика"),
        "找不到 DevTools 連接埠" => ("DevTools port not found", "Порт DevTools не найден"),
        "找不到可偵錯的網頁" => ("No page available for debugging", "Нет доступных страниц для отладки"),
        "無法組出 DevTools 網址" => ("Cannot construct DevTools URL", "Не удалось составить адрес DevTools"),
        "新分頁\tCtrl+T" => ("New tab\tCtrl+T", "Новая вкладка\tCtrl+T"),
        "新無痕分頁\tCtrl+Shift+N" => ("New incognito tab\tCtrl+Shift+N", "Новая вкладка инкогнито\tCtrl+Shift+N"),
        "歷史紀錄\tCtrl+H" => ("History\tCtrl+H", "История\tCtrl+H"),
        "下載\tCtrl+J" => ("Downloads\tCtrl+J", "Загрузки\tCtrl+J"),
        "書籤\tCtrl+Shift+O" => ("Bookmarks\tCtrl+Shift+O", "Закладки\tCtrl+Shift+O"),
        "顯示書籤列" => ("Show bookmarks bar", "Показывать панель закладок"),
        "重新開啟關閉的分頁\tCtrl+Shift+T" => ("Reopen closed tab\tCtrl+Shift+T", "Открыть закрытую вкладку\tCtrl+Shift+T"),
        "全螢幕\tF11" => ("Full screen\tF11", "Во весь экран\tF11"),
        "開發人員工具\tF12" => ("Developer tools\tF12", "Инструменты разработчика\tF12"),
        "從其他瀏覽器匯入…" => ("Import from another browser…", "Импорт из другого браузера…"),
        "結束" => ("Exit", "Выход"),
        "復原" => ("Undo", "Отменить"),
        "剪下" => ("Cut", "Вырезать"),
        "複製" => ("Copy", "Копировать"),
        "貼上" => ("Paste", "Вставить"),
        "全選" => ("Select all", "Выделить всё"),
        "Chrome 線上應用程式商店" => ("Chrome Web Store", "Интернет-магазин Chrome"),
        "Edge 附加元件網站" => ("Edge Add-ons", "Дополнения Edge"),
        "下載的檔案太小，不是擴充功能" => ("The download is too small to be an extension", "Загруженный файл слишком мал для расширения"),
        "下載的檔案不是 Chrome 擴充功能（.crx）" => ("The download is not a Chrome extension (.crx)", "Загруженный файл не является расширением Chrome (.crx)"),
        "擴充功能檔案不完整" => ("Incomplete extension file", "Файл расширения загружен не полностью"),
        "擴充功能內容缺少 manifest.json" => ("The extension lacks manifest.json", "В расширении отсутствует manifest.json"),
        "行動裝置書籤" => ("Mobile bookmarks", "Мобильные закладки"),
        "CSV 檔是空的" => ("The CSV file is empty", "Файл CSV пуст"),
        "找不到 url 欄位" => ("Missing url column", "Нет столбца url"),
        "找不到 username 欄位" => ("Missing username column", "Нет столбца username"),
        "找不到 password 欄位" => ("Missing password column", "Нет столбца password"),
        "書籤選單" => ("Bookmarks menu", "Меню закладок"),
        "WebView2 的密碼資料庫尚未建立，請先正常使用一次瀏覽器再重新啟動以完成匯入。" => ("WebView2 has not created its password database yet. Use the browser once, then restart to finish importing.", "WebView2 ещё не создал базу паролей. Воспользуйтесь браузером и перезапустите его для завершения импорта."),
        "WebView2 密碼資料庫格式不符，略過密碼匯入。" => ("Unexpected WebView2 database format. Password import skipped.", "Неизвестный формат базы WebView2. Импорт паролей пропущен."),
        "找不到 logins 資料表" => ("Table logins not found", "Таблица logins не найдена"),
        "無法建立 WinHTTP 工作階段" => ("Cannot create WinHTTP session", "Не удалось создать сеанс WinHTTP"),
        "無法建立 HTTP 要求" => ("Cannot create HTTP request", "Не удалось создать HTTP-запрос"),
        "給記憶體很少的電腦用的輕量瀏覽器" => ("Lightweight browser for PCs with limited memory", "Лёгкий браузер для компьютеров с малым объёмом памяти"),
        "CSV 檔 (*.csv)\0*.csv\0所有檔案 (*.*)\0*.*\0\0" => ("CSV files (*.csv)\0*.csv\0All files (*.*)\0*.*\0\0", "Файлы CSV (*.csv)\0*.csv\0Все файлы (*.*)\0*.*\0\0"),
        "其他書籤" => ("Other bookmarks", "Другие закладки"),
        "剛剛" => ("Just now", "Только что"),
        "下載的檔案不完整，已丟棄" => ("Discarded incomplete download", "Неполный файл удалён"),
        "下載的檔案不是 Windows 執行檔" => ("The download is not a Windows executable", "Загруженный файл не является программой Windows"),
        "搜尋或輸入網址" => ("Search or type a URL", "Поиск или ввод адреса"),
        "WebView2 沒有回傳環境" => ("WebView2 returned no environment", "WebView2 не вернул среду"),
        "WebView2 沒有回傳控制器" => ("WebView2 returned no controller", "WebView2 не вернул контроллер"),
        "這個版本的 WebView2 Runtime 不支援無痕模式" => ("This WebView2 Runtime version does not support incognito mode", "Эта версия WebView2 не поддерживает режим инкогнито"),
        "無法建立影像緩衝區" => ("Cannot create image buffer", "Не удалось создать буфер изображения"),
        "沒有回傳擴充功能" => ("No extension returned", "Расширение не получено"),
        "找不到這個擴充功能" => ("Extension not found", "Расширение не найдено"),
        " – 切換到這個分頁" => (" – Switch to this tab", " – Перейти на вкладку"),
        "（沒有使用者名稱）" => ("(no username)", "(без имени пользователя)"),
        "開發人員工具" => ("Developer tools", "Инструменты разработчика"),
        "立即重新啟動" => ("Restart now", "Перезапустить"),
        "載入中…" => ("Loading…", "Загрузка…"),
        "常去的網站會出現在這裡。" => ("Frequently visited sites will appear here.", "Здесь появятся часто посещаемые сайты."),
        "小提示：分頁上按滑鼠右鍵可釘選、複製、關閉其他等（釘選的分頁不會被釋放），中鍵＝關閉。圖示變淡的分頁已釋放記憶體，點一下會重新載入。" => ("Right-click a tab to pin, duplicate or close other tabs. Pinned tabs stay loaded. Middle-click to close. Select a faded tab to reload it.", "Правой кнопкой мыши можно закрепить вкладку, создать копию или закрыть другие вкладки. Закреплённые вкладки не выгружаются. Средняя кнопка закрывает вкладку. Нажмите на поблекшую вкладку, чтобы загрузить её снова."),
        "還沒有書籤。開啟網頁後按網址列的 ☆ 或 Ctrl+D 加入。" => ("No bookmarks yet. Open a page and click ☆ in the address bar or press Ctrl+D.", "Закладок пока нет. Откройте страницу и нажмите ☆ в адресной строке или Ctrl+D."),
        "名稱" => ("Name", "Название"),
        "網址" => ("URL", "Адрес"),
        "資料夾（空白＝書籤列）" => ("Folder (blank for bookmarks bar)", "Папка (пусто — панель закладок)"),
        "儲存" => ("Save", "Сохранить"),
        "取消" => ("Cancel", "Отмена"),
        "搜尋歷史紀錄" => ("Search history", "Поиск по истории"),
        "清除全部" => ("Clear all", "Очистить всё"),
        "沒有歷史紀錄" => ("No history", "История пуста"),
        "搜尋密碼" => ("Search passwords", "Поиск по паролям"),
        "沒有儲存的密碼。登入網站時，LiteBrowser 會詢問是否儲存。" => ("No saved passwords. LiteBrowser will offer to save them when you sign in.", "Нет сохранённых паролей. При входе на сайт LiteBrowser предложит сохранить пароль."),
        "開啟擴充功能資料夾" => ("Open extensions folder", "Папка расширений"),
        "貼上 Chrome 線上應用程式商店或 Edge 附加元件網站的網址（或擴充功能 ID），按「安裝」即可下載安裝。" => ("Paste a Chrome Web Store or Edge Add-ons URL or extension ID, then click Install.", "Вставьте ссылку из магазина Chrome или Edge либо идентификатор расширения и нажмите «Установить»."),
        "https://chromewebstore.google.com/detail/… 或 https://microsoftedge.microsoft.com/addons/detail/…" => ("Chrome Web Store or Edge Add-ons URL", "Ссылка на расширение для Chrome или Edge"),
        "安裝" => ("Install", "Установить"),
        "或者，把「解壓縮後」的擴充功能資料夾（含 manifest.json）放進擴充功能資料夾，再按「重新載入」。\n例如 uBlock Origin Lite：到 GitHub 下載 uBOLite_x.x.x.chromium.zip，解壓縮成一個資料夾放進去。\n注意：WebView2 不會顯示擴充功能的工具列按鈕，所以需要點按鈕操作的擴充功能（例如密碼管理器）無法使用。" => ("Or place an unpacked extension folder containing manifest.json in the extensions folder and click Reload.\nFor uBlock Origin Lite, download uBOLite_x.x.x.chromium.zip from GitHub and extract it there.\nWebView2 hides extension toolbar buttons. Extensions that depend on them, such as some password managers, won't work.", "Можно поместить распакованную папку с manifest.json в папку расширений и нажать «Обновить».\nДля uBlock Origin Lite скачайте uBOLite_x.x.x.chromium.zip с GitHub и распакуйте архив в отдельную папку внутри неё.\nWebView2 не показывает кнопки расширений. Расширения, которым они нужны, например некоторые менеджеры паролей, работать не будут."),
        "移除" => ("Remove", "Удалить"),
        "重新偵測" => ("Scan again", "Найти снова"),
        "書籤與歷史紀錄" => ("Bookmarks and history", "Закладки и история"),
        "直接讀取瀏覽器的檔案，不需要你先匯出任何東西。\n請先關閉要匯入的瀏覽器（檔案被鎖住就讀不到），再勾選設定檔：" => ("LiteBrowser reads these files directly. No export is needed.\nClose the source browser to unlock the files, then select profiles.", "LiteBrowser читает эти файлы напрямую. Экспорт не требуется.\nЗакройте исходный браузер, чтобы снять блокировку файлов, и выберите профили."),
        "找不到已安裝的 Chrome、Edge、Brave 或 Firefox 設定檔。" => ("No Chrome, Edge, Brave or Firefox profiles found.", "Профили Chrome, Edge, Brave и Firefox не найдены."),
        "匯入勾選的設定檔" => ("Import selected profiles", "Импортировать выбранные профили"),
        "只有「密碼」需要你先匯出 CSV，書籤和歷史不用。\n密碼在各瀏覽器裡是加密的，而且 Chrome 新版的 app-bound 加密本來就讀不出來；直接去解別人的密碼庫，寫出來的程式和竊密軟體沒兩樣，所以改走官方匯出。\n做法：在原瀏覽器的密碼設定選「匯出密碼」（會要求你驗證身分）存成 CSV，再按下面的按鈕選擇，然後重新啟動一次 LiteBrowser。" => ("Only passwords require a CSV export. Bookmarks and history do not.\nBrowsers encrypt passwords. Recent Chrome versions use app-bound encryption. LiteBrowser uses the official export process to protect your credentials.\nIn the source browser's password settings, choose Export passwords, verify your identity and save the CSV. Select it below and restart LiteBrowser.", "Экспорт в CSV нужен только для паролей. Закладки и история импортируются напрямую.\nБраузеры шифруют пароли. Новые версии Chrome привязывают их к приложению. Для защиты данных LiteBrowser использует официальный экспорт.\nВ настройках паролей исходного браузера выберите экспорт паролей, подтвердите личность и сохраните CSV. Выберите файл ниже и перезапустите LiteBrowser."),
        "選擇密碼 CSV 檔…" => ("Choose password CSV…", "Выбрать CSV с паролями…"),
        "預設瀏覽器" => ("Default browser", "Браузер по умолчанию"),
        "LiteBrowser 是預設瀏覽器" => ("LiteBrowser is your default browser", "LiteBrowser — браузер по умолчанию"),
        "設成預設瀏覽器" => ("Make LiteBrowser the default", "Сделать LiteBrowser браузером по умолчанию"),
        "其他程式裡的連結會在這裡開啟" => ("Links from other apps open here", "Ссылки из других приложений открываются здесь"),
        "按下後在 Windows 設定裡選 LiteBrowser，其他程式裡的連結就會在這裡開啟" => ("Select LiteBrowser in Windows Settings to open links from other apps here.", "Выберите LiteBrowser в параметрах Windows, чтобы открывать здесь ссылки из других программ."),
        "設為預設" => ("Set as default", "Выбрать"),
        "外觀" => ("Appearance", "Внешний вид"),
        "深色模式" => ("Dark mode", "Тёмная тема"),
        "瀏覽器介面變成深色；有深色版面的網站也會跟著換" => ("Use a dark theme for the browser and sites that support it.", "Включить тёмную тему для браузера и сайтов, которые её поддерживают."),
        "記憶體" => ("Memory", "Память"),
        "同時保留網頁的分頁數" => ("Maximum loaded tabs", "Число загруженных вкладок"),
        "含目前分頁；其餘的背景分頁會被釋放，點回去時重新載入" => ("Includes the active tab. Other background tabs reload when selected.", "Включая текущую вкладку. Остальные выгружаются и загружаются при выборе."),
        "背景分頁凍結時間（秒）" => ("Freeze background tabs after (seconds)", "Замораживать вкладки через (сек.)"),
        "凍結的分頁停止執行，但網頁留在記憶體裡" => ("Frozen pages stop running but stay in memory.", "В замороженной вкладке страница приостановлена, но остаётся в памяти."),
        "背景分頁釋放時間（分鐘）" => ("Discard background tabs after (minutes)", "Выгружать вкладки через (мин.)"),
        "記憶體上限（MB）" => ("Memory limit (MB)", "Лимит памяти (МБ)"),
        "超過時先釋放最佔記憶體的分頁" => ("Discard the tab using the most memory first.", "Сначала выгружается вкладка с наибольшим расходом памяти."),
        "瀏覽" => ("Browsing", "Просмотр страниц"),
        "啟動時恢復上次的分頁" => ("Restore tabs on startup", "Восстанавливать вкладки при запуске"),
        "封鎖廣告與追蹤網域" => ("Block ads and trackers", "Блокировать рекламу и трекеры"),
        "內建清單之外，可在 blocklist.txt 每行加一個網域；存檔後重新啟動生效" => ("Add domains to blocklist.txt, one per line, to extend the built-in list. Save and restart.", "Дополните встроенный список в blocklist.txt, по одному домену на строку. Сохраните и перезапустите браузер."),
        "編輯清單" => ("Edit list", "Изменить список"),
        "搜尋網址" => ("Search URL", "Адрес поиска"),
        "{} 會換成搜尋文字；按 Enter 儲存" => ("{} stands for the search query. Press Enter to save.", "{} заменяется поисковым запросом. Нажмите Enter для сохранения."),
        "MCP 服務（讓 LLM 操作瀏覽器）" => ("MCP service for AI assistants", "Служба MCP для ИИ-ассистентов"),
        "開啟 MCP 服務" => ("Enable MCP service", "Включить службу MCP"),
        "Claude 等 LLM 用下面的網址連進來操作這個瀏覽器。網址每次啟動都會換，也會寫進資料夾的 mcp-url.txt" => ("Claude and other clients can control the browser at this URL. It changes on each launch and is saved to mcp-url.txt.", "Claude и другие клиенты могут управлять браузером по этому адресу. Он меняется при запуске и записывается в mcp-url.txt."),
        "讓 Claude 等 LLM 操作這個瀏覽器。會在下次啟動時開啟。" => ("Claude and other clients can control the browser after the next launch.", "После перезапуска Claude и другие клиенты смогут управлять браузером."),
        "讓 Claude 等 LLM 操作這個瀏覽器；重新啟動後生效" => ("Allow Claude and other clients to control the browser. Restart to apply.", "Разрешить Claude и другим клиентам управлять браузером. Требуется перезапуск."),
        "複製網址" => ("Copy URL", "Копировать адрес"),
        "MCP 位址與連接埠" => ("MCP address and port", "Адрес и порт MCP"),
        "127.0.0.1＝只有這台電腦能連；0.0.0.0＝其他電腦也能連。連接埠 0＝自動選。位址按 Enter 儲存；重新啟動後生效" => ("127.0.0.1 is local only. 0.0.0.0 allows remote access. Port 0 selects a free port. Press Enter to save the address and restart.", "127.0.0.1 — только этот компьютер. 0.0.0.0 — удалённый доступ. Порт 0 — автовыбор. Сохраните адрес клавишей Enter и перезапустите браузер."),
        "注意：其他電腦也能連（Windows 防火牆會先詢問是否允許），拿到網址的人都能操作這個瀏覽器，包括已登入的網站。連接埠 0＝自動選；重新啟動後生效" => ("Warning! Windows Firewall may ask for permission. Anyone with the URL can control this browser remotely, including signed-in sites. Port 0 selects a free port. Restart to apply.", "Внимание! Брандмауэр Windows может запросить разрешение. Любой, у кого есть адрес, сможет управлять браузером удалённо, включая сайты с активным входом. Порт 0 — автовыбор. Требуется перезапуск."),
        "系統" => ("System", "Система"),
        "停用 GPU" => ("Disable GPU", "Отключить GPU"),
        "VDI 沒有顯示卡時建議開啟；重新啟動後生效" => ("Recommended for VDI without graphics hardware. Restart to apply.", "Рекомендуется для VDI без видеокарты. Требуется перезапуск."),
        "開發人員工具的位置" => ("Developer tools position", "Расположение инструментов разработчика"),
        "也可以用開發人員工具上方的按鈕切換" => ("You can also use the buttons above the tools.", "Можно использовать кнопки над панелью инструментов."),
        "左側" => ("Left", "Слева"),
        "下方" => ("Bottom", "Снизу"),
        "右側" => ("Right", "Справа"),
        "更新" => ("Updates", "Обновления"),
        "自動更新" => ("Automatic updates", "Автоматические обновления"),
        "啟動時到 GitHub 檢查新版，有的話在背景下載，重新啟動後換上" => ("Check GitHub at startup, download updates in the background and install on restart.", "Проверять GitHub при запуске, загружать обновления в фоне и устанавливать при перезапуске."),
        "目前版本 " => ("Current version ", "Версия "),
        "檢查中…" => ("Checking…", "Проверка…"),
        "檢查更新" => ("Check for updates", "Проверить обновления"),
        "資料" => ("Data", "Данные"),
        "查看 LiteBrowser 儲存的帳號與密碼" => ("View accounts and passwords saved in LiteBrowser.", "Просмотр учётных записей и паролей, сохранённых в LiteBrowser."),
        "查看…" => ("View…", "Показать…"),
        "Chrome、Edge、Brave、Firefox 的書籤、歷史紀錄與密碼" => ("Bookmarks, history and passwords from Chrome, Edge, Brave and Firefox", "Закладки, история и пароли из Chrome, Edge, Brave и Firefox"),
        "匯入…" => ("Import…", "Импорт…"),
        "資料夾" => ("Folder", "Папка"),
        "\n書籤、歷史紀錄、Cookie 與儲存的密碼都在這裡" => ("\nBookmarks, history, cookies and saved passwords are stored here.", "\nЗдесь хранятся закладки, история, файлы cookie и пароли."),
        "開啟資料夾" => ("Open folder", "Открыть папку"),
        "執行紀錄的詳細程度" => ("Log detail", "Уровень журнала"),
        "一般：啟動、分頁、錯誤。回報問題時附上 litebrowser.log" => ("Normal logs startup, tabs and errors. Attach litebrowser.log to issue reports.", "Обычный — запуск, вкладки и ошибки. Прикрепляйте litebrowser.log к сообщениям об ошибках."),
        "詳細：再加上每個操作、網頁的錯誤訊息與被封鎖的請求。查完問題請調回一般" => ("Detailed adds actions, page errors and blocked requests. Return to Normal after troubleshooting.", "Подробный — также действия, ошибки страниц и заблокированные запросы. После проверки верните обычный уровень."),
        "最詳細：所有事件（含輸入的網址，無痕分頁除外）、每 2 秒的記憶體、視窗訊息。檔案長得很快，查完問題請調回一般" => ("Trace logs all events, typed URLs outside incognito, memory every 2 seconds and window messages. Logs grow quickly. Return to Normal after troubleshooting.", "Полный — все события, введённые адреса вне инкогнито, память каждые 2 секунды и сообщения окна. Файл быстро растёт. После проверки верните обычный уровень."),
        "一般" => ("Normal", "Обычный"),
        "詳細" => ("Detailed", "Подробный"),
        "最詳細" => ("Trace", "Полный"),
        "開啟紀錄檔" => ("Open log", "Открыть журнал"),
        "贊助開發" => ("Support development", "Поддержать разработку"),
        "不安全" => ("Not secure", "Не защищено"),
        "編輯書籤" => ("Edit bookmark", "Изменить закладку"),
        "空白＝書籤列" => ("Blank for bookmarks bar", "Пусто — панель закладок"),
        "看不出擴充功能 ID。請貼上商店頁面的網址，例如 https://chromewebstore.google.com/detail/名稱/擴充功能ID 或 https://microsoftedge.microsoft.com/addons/detail/名稱/擴充功能ID。" => ("Cannot identify the extension. Paste its store URL, e.g. https://chromewebstore.google.com/detail/name/id or https://microsoftedge.microsoft.com/addons/detail/name/id.", "Не удалось определить расширение. Вставьте ссылку на него, например https://chromewebstore.google.com/detail/name/id или https://microsoftedge.microsoft.com/addons/detail/name/id."),
        "語言" => ("Language", "Язык"),
        "重新啟動 LiteBrowser 後生效。" => ("Restart LiteBrowser to apply the language.", "Перезапустите LiteBrowser, чтобы сменить язык."),
        "尚未發佈此分支的版本" => ("This fork has no releases yet", "У этого форка пока нет релизов"),
        _ => return key,
    };
    match language {
        Language::English => en,
        Language::Russian => ru,
        Language::TraditionalChinese => key,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slint_labels_have_translations() {
        let ui = include_str!("../ui/app.slint");
        let mut count = 0;
        for part in ui.split("I18n.translate(\"").skip(1) {
            let key = part.split('"').next().unwrap().replace("\\n", "\n");
            for language in [Language::English, Language::Russian] {
                let value = translate(language, &key);
                assert!(!value.is_empty() && value != key, "{language:?}: {key}");
            }
            assert_eq!(translate(Language::TraditionalChinese, &key), key);
            count += 1;
        }
        assert!(count > 100);
    }

    #[test]
    fn preserve_shortcuts_and_csv_filter_terminators() {
        for language in [Language::English, Language::Russian, Language::TraditionalChinese] {
            assert!(translate(language, "新分頁\tCtrl+T").ends_with("\tCtrl+T"));
            let filter = translate(language, "CSV 檔 (*.csv)\0*.csv\0所有檔案 (*.*)\0*.*\0\0");
            assert!(filter.ends_with("\0*.*\0\0"));
            assert_eq!(filter.matches('\0').count(), 5);
        }
    }
}
