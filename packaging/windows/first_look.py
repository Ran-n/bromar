#!/usr/bin/env python3
"""
Authors: Ran# <ran.hash@proton.me>
Created: 2026/12/28 03:09:11.739735
Revised: 2026/12/28 18:44:25.656056

Opens the real program and looks at it as a person would, before a release:

    python packaging/windows/first_look.py <bromar.exe> <folder for the pictures> [light|dark]

Fails if the window opens incomplete or without its icon, if a second copy opens beside the first, if a game begins
without a licence, or if the program doesn't close by itself. The pictures are for you to look at.
It keeps its games in a folder of its own, plays no sound and never moves the mouse: clicks and keys go to the
window as messages. Needs Pillow.
"""

import ctypes
import json
import subprocess
import sys
import tempfile
import time
from ctypes import wintypes
from pathlib import Path

from PIL import Image, ImageChops, ImageStat

user, gdi = ctypes.WinDLL("user32"), ctypes.WinDLL("gdi32")
HANDLE, INT = ctypes.c_void_p, ctypes.c_int
SENT = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM]
SIGNATURES = (
    (user.PostMessageW, SENT, wintypes.BOOL),
    (user.SendMessageW, SENT, HANDLE),
    (user.GetWindowDC, [wintypes.HWND], HANDLE),
    (user.ReleaseDC, [wintypes.HWND, HANDLE], INT),
    (user.PrintWindow, [wintypes.HWND, HANDLE, wintypes.UINT], wintypes.BOOL),
    (gdi.CreateCompatibleDC, [HANDLE], HANDLE),
    (gdi.CreateCompatibleBitmap, [HANDLE, INT, INT], HANDLE),
    (gdi.SelectObject, [HANDLE, HANDLE], HANDLE),
    (gdi.GetBitmapBits, [HANDLE, wintypes.LONG, HANDLE], wintypes.LONG),
    (gdi.DeleteObject, [HANDLE], wintypes.BOOL),
    (gdi.DeleteDC, [HANDLE], wintypes.BOOL),
)
for function, takes, gives in SIGNATURES:
    function.argtypes, function.restype = takes, gives

CLOSE, GET_ICON, KEY_DOWN, KEY_UP = 0x10, 0x7F, 0x100, 0x101
MOVE, PRESS, RELEASE = 0x200, 0x201, 0x202
WHOLE_WINDOW = 2
ENTER = (13, 28)
FRAMES = 12
LONGEST_START, LONGEST_END = 60, 30
"""Seconds. Long, because the first start after a build waits for the virus scanner."""
SAME = 2.0
"""How much two pictures of the same screen may differ, from 0 to 255."""


def window_of(process: int) -> int | None:
    """The visible window of the program."""
    found = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def each(window: int, _: int) -> bool:
        owner, title = wintypes.DWORD(), ctypes.create_unicode_buffer(99)
        user.GetWindowThreadProcessId(window, ctypes.byref(owner))
        user.GetWindowTextW(window, title, 99)
        if owner.value == process and user.IsWindowVisible(window) and title.value == "Bromar":
            found.append(window)
        return True

    user.EnumWindows(each, 0)
    return found[0] if found else None


def picture(window: int) -> Image.Image:
    box = wintypes.RECT()
    user.GetWindowRect(window, ctypes.byref(box))
    size = (box.right - box.left, box.bottom - box.top)
    screen = user.GetWindowDC(window)
    memory, bitmap = (
        gdi.CreateCompatibleDC(screen),
        gdi.CreateCompatibleBitmap(screen, *size),
    )
    before = gdi.SelectObject(memory, bitmap)
    user.PrintWindow(window, memory, WHOLE_WINDOW)
    dots = ctypes.create_string_buffer(size[0] * size[1] * 4)
    gdi.GetBitmapBits(bitmap, len(dots), dots)
    gdi.SelectObject(memory, before)
    gdi.DeleteObject(bitmap)
    gdi.DeleteDC(memory)
    user.ReleaseDC(window, screen)
    return Image.frombuffer("RGB", size, dots, "raw", "BGRX", 0, 1).copy()


def click(window: int, x: int, y: int) -> None:
    """Presses a place, counted from the corner under the title bar."""
    for message, button in ((MOVE, 0), (PRESS, 1), (RELEASE, 0)):
        user.PostMessageW(window, message, button, y << 16 | x)
        time.sleep(0.15)
    time.sleep(1)


def press(window: int, key: tuple[int, int]) -> None:
    code, place = key
    user.PostMessageW(window, KEY_DOWN, code, place << 16 | 1)
    time.sleep(0.1)
    user.PostMessageW(window, KEY_UP, code, place << 16 | 0xC0000001)
    time.sleep(3)


def command(program: str, data: Path) -> list[str]:
    """Without the trial, of which this computer has only one."""
    return [program, "--data", str(data), "--silent", "--no-trial"]


def start(program: str, data: Path) -> tuple[subprocess.Popen, int]:
    began = time.monotonic()
    process = subprocess.Popen(command(program, data))
    while not (window := window_of(process.pid)):
        if process.poll() is not None or time.monotonic() - began > LONGEST_START:
            process.kill()
            sys.exit("the window never opened")
        time.sleep(0.01)
    print(f"opened after {time.monotonic() - began:.1f} s")
    return process, window


def end(process: subprocess.Popen, window: int) -> None:
    began = time.monotonic()
    user.PostMessageW(window, CLOSE, 0, 0)
    code = process.wait(LONGEST_END)
    print(f"closed after {time.monotonic() - began:.1f} s")
    check(code == 0, f"it ended with {code}")


def check(right: bool, wrong: str) -> None:
    if not right:
        raise AssertionError(wrong)


def film(window: int, folder: Path) -> None:
    """The first moments, which must already look like the screen that stays."""
    frames = [picture(window) for _ in range(FRAMES)]
    time.sleep(2)
    settled = picture(window)
    width, height = 480, 296
    strip = Image.new("RGB", (width * 4, height * 3))
    for number, frame in enumerate(frames):
        strip.paste(frame.resize((width, height)), (number % 4 * width, number // 4 * height))
    strip.save(folder / "launch.png")
    settled.save(folder / "start.png")
    for number, frame in enumerate(frames):
        check(frame.size == settled.size, "the window changed its size while it opened")
        apart = sum(ImageStat.Stat(ImageChops.difference(frame, settled)).mean) / 3
        check(
            apart < SAME,
            f"picture {number} of the launch isn't complete: see launch.png",
        )


def first_visit(program: str, data: Path, folder: Path) -> None:
    process, window = start(program, data)
    try:
        film(window, folder)
        icons = [user.SendMessageW(window, GET_ICON, size, 0) for size in (0, 1)]
        check(all(icons), "the window has no icon of its own")
        second = subprocess.run(command(program, data), timeout=LONGEST_START, check=False)
        check(
            second.returncode == 0 and process.poll() is None,
            "a second copy did something else than step aside",
        )
        # Where New game would be, then Begin. Without a licence neither is there.
        click(window, 232, 688)
        press(window, ENTER)
        picture(window).save(folder / "locked.png")
        end(process, window)
    finally:
        process.kill()
    check(not any((data / "games").glob("*.json")), "a game began without a licence")


def second_visit(program: str, data: Path, folder: Path) -> None:
    process, window = start(program, data)
    try:
        time.sleep(2)
        picture(window).save(folder / "again.png")
        end(process, window)
    finally:
        process.kill()


def main(program: str, pictures: str, scheme: str = "light") -> None:
    user.SetProcessDPIAware()
    program, folder = str(Path(program).resolve(strict=True)), Path(pictures)
    folder.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as data:
        settings = {"windowed": True, "language": "en", "scheme": scheme}
        (Path(data) / "settings.json").write_text(json.dumps(settings))
        first_visit(program, Path(data), folder)
        second_visit(program, Path(data), folder)
    print(f"passed; now look at the pictures in {folder}")


if __name__ == "__main__":
    if len(sys.argv) not in (3, 4):
        sys.exit(__doc__)
    main(*sys.argv[1:])
