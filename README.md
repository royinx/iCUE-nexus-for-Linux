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

# 3. Navigate to example and launch
cd example && bash nexus_pad.sh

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
