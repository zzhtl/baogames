#!/usr/bin/env bash
# 无头截图。开发机没有显示器（XDG_SESSION_TYPE=tty），所以用 Xvfb 提供 X server、
# lavapipe 提供软件 Vulkan，把游戏真的跑起来再抓画面。
#
#   ./scripts/capture.sh            # 全部场景（单进程跑完，含鼠标与键盘菜单回归）
#   ./scripts/capture.sh menu_library
#   ./scripts/capture.sh islands_wide  # 群岛 13 款的宽屏画面
#
# 产物写 preview_out/capture/，.gitignore 已忽略 preview_out。
# 存档重定向到同一目录，避免污染入库的 baogames.save。
set -euo pipefail
cd "$(dirname "$0")/.."
OUT=preview_out/capture
if [[ ${1:-} == islands_wide ]]; then
  OUT=preview_out/capture_wide
fi
mkdir -p "$OUT"

LVP=/usr/share/vulkan/icd.d/lvp_icd.json
if [[ ! -f $LVP ]]; then
  LVP=/usr/share/vulkan/icd.d/lvp_icd.$(uname -m).json
fi

xvfb-run -a -s "-screen 0 1280x720x24" \
  env \
    VK_ICD_FILENAMES="$LVP" \
    VK_DRIVER_FILES="$LVP" \
    WGPU_BACKEND=vulkan \
    LIBGL_ALWAYS_SOFTWARE=1 \
    BAOGAMES_SAVE_PATH="$OUT/baogames.save" \
    RUST_LOG="${RUST_LOG:-warn}" \
  cargo run --features devtools -- --capture "${1:-all}" --out "$OUT"

# 游戏画面仅裁黑边并保留原生像素；大厅保留原图。
if [[ ${1:-} == islands_wide ]]; then
  python3 scripts/win_to_canvas.py --wide "$OUT"/*_win.png
else
  python3 scripts/win_to_canvas.py "$OUT"/*_win.png
fi
