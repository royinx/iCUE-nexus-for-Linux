# iCUE Nexus Linux Pad

A lightweight controller to run the **Corsair iCUE Nexus** on Linux.

---

## 🚫 macOS Limitation

* **Linux:** Fully supported.
* **macOS: NOT supported.** macOS treats the Nexus as a high-security Input Device and blocks all write operations (writing action), making screen rendering impossible.

---

## **🕒 Clock Mode:** 
![](img/clock.jpg)
        
---

## **📱 Button Mode:** 
![](img/button.jpg)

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

## 📝 Todo Mode

![](img/todo.jpg)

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

### Setup device write permission
```bash
echo 'SUBSYSTEM=="hidraw", ATTRS{idVendor}=="1b1c", ATTRS{idProduct}=="1b8e", MODE="0666"' | sudo tee /etc/udev/rules.d/99-icue-nexus.rules
sudo udevadm control --reload-rules && sudo udevadm trigger
```


---

### Auto Start Registration

Create the systemd user service file:
```bash
nano ~/.config/systemd/user/nexus_pad.service
```

Paste the following config. Make sure to update `/home/user/` to your actual path (so `button.csv` and `todo.json` can be loaded correctly):

```ini
[Unit]
Description=Corsair iCue Nexus Pad Startup Application
After=graphical-session.target

[Service]
Type=simple
Environment=DISPLAY=:1
Environment=XAUTHORITY=%h/.Xauthority
WorkingDirectory=/home/user/iCUE-nexus-for-Linux/example

ExecStartPre=/bin/sleep 2
ExecStart=/home/user/iCUE-nexus-for-Linux/target/release/nexus_pad button
Restart=on-failure
RestartSec=5

[Install]
WantedBy=graphical-session.target
```

Enable and start the service instantly:

```bash
systemctl --user daemon-reload
systemctl --user enable --now nexus_pad.service
```

---

### File Directory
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