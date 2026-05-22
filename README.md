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
bash nexus_pad.sh clock
bash nexus_pad.sh button 
bash nexus_pad.sh todo

```

---

## **🕒 1. Clock Mode:** 
    * If cannot find button from button.csv (missing file / button = 0 )

![](img/clock.jpg)
        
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
![](img/button.jpg)

---

## 📝 3. Todo Mode

* **Storage:** Automatically saved to `todo.json` next to `nexus_pad.sh`.
* **Layout & Style:** 
  * Displays tasks in a clear, large font (`FONT_8X13`).
  * Shows progress in `[ Total ] Current.` format (e.g., `[ 3 ] 1. Clean the desk`).
* **Interactions:**
  * **Tap Task Area (Left 0-480px):** Triggers completion. The text turns gray with a red strikethrough, and the checkbox turns solid green. After a **3-second delay**, the task is automatically moved to the "Done" list.
  * **`< PREV` Button (Middle 480-560px):** Cycle to the previous todo item (perfectly center-aligned).
  * **`NEXT >` Button (Right 560-640px):** Cycle to the next todo item (perfectly center-aligned).

### Initial `todo.json` Example
If `todo.json` does not exist, it will automatically generate one with default tasks:
```json
{
  "todo": [
    "Buy some milk",
    "Rust coding task",
    "Clean the desk"
  ],
  "done": []
}
```

![](img/todo.jpg)
---



### 4. File Directory
```
.
├── Cargo.toml
├── dockerfile
├── example/
│   ├── button.csv
│   ├── todo.json
│   └── nexus_pad.sh
└── src/                # Core Source Code
    ├── main.rs         # System entry point: handles CLI routing, Ctrl+C signals, and the HID event loop
    ├── app_mode.rs     # Core Trait framework defining standard rules (init, update) for all sub-modes
    ├── icue_nexus.rs   # Low-level hardware abstractions: screen rendering protocols and raw coordinate processing
    ├── font.ttf        
    └── modes/          
        ├── mod.rs      # Submodule registry and exposure tree
        ├── clock.rs    
        ├── shortcut.rs 
        └── todo.rs     

```