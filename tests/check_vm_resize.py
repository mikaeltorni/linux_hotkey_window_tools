"""Exercise idle activation and pointer-driven resizing in a disposable X11 VM."""

import os
import re
import subprocess
import time


def read_geometry(window):
    """Read the GTK fixture's current X11 client geometry.

    Parameters: window - numeric X11 window identifier.
    Returns: the client x and y position, width and height.
    """
    print(f"window={window}")
    report = subprocess.check_output(
        ["xwininfo", "-id", window], text=True, env=dict(os.environ, LC_ALL="C"), timeout=5
    )
    geometry = tuple(int(re.search(pattern, report).group(1)) for pattern in (
        r"Absolute upper-left X:\s*(-?\d+)", r"Absolute upper-left Y:\s*(-?\d+)",
        r"Width:\s*(\d+)", r"Height:\s*(\d+)",
    ))
    print(geometry)
    return geometry


assert os.environ.get("HWT_VM_TEST") == "1", "Run only inside the disposable X11 test VM"
title = "Hotkey Tools VM Resize Regression"
fixture = subprocess.Popen(
    ["python3", "-c",
     "import gi; gi.require_version('Gtk', '3.0'); from gi.repository import Gtk; "
     "import sys; window = Gtk.Window(title=sys.argv[1]); window.set_default_size(420, 300); "
     "window.show_all(); Gtk.main()", title],
    stdin=subprocess.DEVNULL,
)
try:
    found = subprocess.check_output(
        ["xdotool", "search", "--sync", "--onlyvisible", "--name", f"^{title}$"],
        text=True, timeout=10,
    )
    clients = [window for window in found.splitlines() if subprocess.check_output(
        ["xprop", "-id", window, "_NET_WM_PID"], text=True, timeout=5
    ).strip().endswith(f"= {fixture.pid}")]
    assert len(clients) == 1, (found, clients)
    window = clients[0]
    subprocess.run(["xdotool", "windowactivate", "--sync", window], check=True, timeout=5)
    subprocess.run(["xdotool", "windowmove", window, "270", "215"], check=True, timeout=5)
    time.sleep(0.8)
    before = read_geometry(window)
    near_center = (str(before[0] + before[2] // 2 + 20), str(before[1] + before[3] // 2 + 20))
    subprocess.run(["xdotool", "mousemove", *near_center, "keydown", "Alt_L", "keydown", "Super_L",
                    "keydown", "e"], check=True, timeout=5)
    try:
        time.sleep(0.7)
        stationary = read_geometry(window)
        assert stationary == before, ("stationary pointer changed geometry", before, stationary)
        pointer = subprocess.check_output(["xdotool", "getmouselocation", "--shell"], text=True, timeout=5)
        x, y = (int(value) for value in re.findall(r"^[XY]=(\d+)$", pointer, re.M))
        subprocess.run(["xdotool", "mousemove", str(x + 48), str(y + 37)], check=True, timeout=5)
        time.sleep(0.7)
        larger = read_geometry(window)
        subprocess.run(["xdotool", "mousemove", str(x - 40), str(y - 30)], check=True, timeout=5)
        time.sleep(0.7)
        smaller = read_geometry(window)
    finally:
        subprocess.run(["xdotool", "keyup", "e", "keyup", "Super_L", "keyup", "Alt_L"],
                       check=True, timeout=5)

    assert larger[2] > before[2] + 40 and larger[3] > before[3] + 35, (before, larger)
    assert smaller[2] < before[2] - 40 and smaller[3] < before[3] - 25, (before, smaller)
    center = tuple(before[axis] + before[axis + 2] / 2 for axis in (0, 1))
    for frame in (larger, smaller):
        assert all(abs(frame[axis] + frame[axis + 2] / 2 - center[axis]) <= 3 for axis in (0, 1)), (center, frame)
    subprocess.run(["xdotool", "mousemove", str(x + 20), str(y + 20)], check=True, timeout=5)
    time.sleep(0.4)
    assert read_geometry(window) == smaller, ("size changed after releasing Super", smaller)
finally:
    fixture.terminate()
    fixture.wait(timeout=5)

print("PASS: resize keeps the initial frame, follows pointer motion about the center, and ends on release")
