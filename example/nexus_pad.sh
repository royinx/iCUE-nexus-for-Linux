#!/bin/bash
NEXUS_PAD=../target/release/nexus_pad

REAL_USER=$USER
USER_HOME=$HOME

echo "[*] 安全考量：先將所有 hidraw 裝置權限恢復為 0600..."
sudo chmod 0600 /dev/hidraw*

echo "[*] scanning iCue Nexus (1b1c:1b8e)..."
FOUND_NEXUS=0

pkill nexus_pad
for dev in /dev/hidraw*; do
    if [ -e "$dev" ]; then
        # 查詢該裝置的資訊
        dev_info=$(udevadm info -a -n "$dev" 2>/dev/null)
        
        # 精確比對 Vendor ID 和 Product ID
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

echo "[*] 正在將 nexus_pad 送入背景執行 (使用 nohup)..."
nohup env DISPLAY=:1 \
          XAUTHORITY="${USER_HOME}/.Xauthority" \
          PATH="${PATH}:/usr/bin:/usr/local/bin" \
          $NEXUS_PAD > nexus.log 2>&1 &

echo "[✓] 啟動成功！其餘 hidraw 裝置保持鎖定狀態。你可以安全關閉此 Terminal 了。"
echo ""
echo "To terminate : pkill nexus_pad"
echo ""