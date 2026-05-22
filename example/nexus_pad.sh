#!/bin/bash
NEXUS_PAD=../target/release/nexus_pad

REAL_USER=$USER
USER_HOME=$HOME

# ─── 💡 修改：嚴格檢查參數，不接受空白 ───
TARGET_MODE=$(echo "$1" | tr '[:upper:]' '[:lower:]')

if [ "$TARGET_MODE" != "clock" ] && [ "$TARGET_MODE" != "button" ] && [ "$TARGET_MODE" != "todo" ]; then
    echo "[X] 錯誤：請指定啟動模式！"
    echo "正確使用方法：$0 [clock | button | todo]"
    exit 1
fi

echo "[*] 安全考量：先將所有 hidraw 裝置權限恢復為 0600..."
sudo chmod 0600 /dev/hidraw*

echo "[*] scanning iCue Nexus (1b1c:1b8e)..."
FOUND_NEXUS=0

pkill nexus_pad
for dev in /dev/hidraw*; do
    if [ -e "$dev" ]; then
        dev_info=$(udevadm info -a -n "$dev" 2>/dev/null)
        
        if echo "$dev_info" | grep -q 'ATTRS{idVendor}=="1b1c"' && echo "$dev_info" | grep -q 'ATTRS{idProduct}=="1b8e"'; then
            echo "[✓] 成功找到 iCue Nexus 節點: $dev"
            echo "[*] 僅解鎖此裝置權限至 0666..."
            sudo chmod 0666 "$dev"
            FOUND_NEXUS=1
        fi
    fi
done

if [ $FOUND_NEXUS -eq 0 ]; then
    echo "[X] 錯誤：找不到 iCue Nexus 裝置，請確認 USB 是否已連線。"
    exit 1
fi

# ─── 💡 將經檢查後的 TARGET_MODE 傳入執行檔 ───
echo "[*] 正在將 nexus_pad 以 [$TARGET_MODE] 模式送入背景執行..."
nohup env DISPLAY=:1 \
          XAUTHORITY="${USER_HOME}/.Xauthority" \
          PATH="${PATH}:/usr/bin:/usr/local/bin" \
          $NEXUS_PAD "$TARGET_MODE" > nexus.log 2>&1 &

echo "[✓] 啟動成功！其餘 hidraw 裝置保持鎖定狀態。你可以安全關閉此 Terminal 了。"
echo ""
echo "To terminate : pkill nexus_pad"
echo ""