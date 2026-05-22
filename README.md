# iCUE Nexus Linux Pad

A lightweight controller to run the **Corsair iCUE Nexus** on Linux.

---

## 🚫 macOS Limitation

* **Linux:** Fully supported.
* **macOS: NOT supported.** macOS treats the Nexus as a high-security Input Device and blocks all write operations (writing action), making screen rendering impossible.

---

## 🚀 Quick Start

```bash
# 1. Build the Docker image
docker build -t nexus_build .

# 2. Run the container and mount workspace
docker run --rm -it -v $PWD:/app -w /app nexus_build

cd example

# 3. launch with mode
nexus_pad.sh todo
nexus_pad.sh clock
nexus_pad.sh button 

```

---

## **🕒 1. Clock Mode:** 
    * If cannot find button from button.csv (missing file / button = 0 )
        
---

## **📱 2. Button Mode:** 
    * Locate button.csv (next to nexus_pad.sh)
    * button.csv have >= 1 rows.

`button.csv` supports complex command arguments, including nested spaces, commas, and double quotes.

```csv
button_name,button_command
"Steam","steam"
"MPV","mpv --force-window --idle"
"Folder","dolphin"
"Music Player","strawberry"
"Airpod","bash ~/connect_airpod.sh"
"Double Quote","zen-browser --search ""github, repository"""
```

> 💡 **Tip:** To include literal double quotes inside a command (like the last row), escape them by using two consecutive double quotes "".

---




src/
├── main.rs
├── icue_nexus.rs
├── app_mode.rs      # 定義 Trait 的核心
└── modes/           # 新建這個資料夾
    ├── mod.rs       # 負責匯出子模組
    ├── clock.rs     # 時鐘模式
    ├── shortcut.rs  # 快捷鍵模式
    └── todo.rs      # 待辦事項模式