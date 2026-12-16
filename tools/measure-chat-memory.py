"""Measure detached chat windows on Windows: python measure-chat-memory.py PATH_TO_EXE"""
import argparse
import ctypes
from ctypes import wintypes
import os
from pathlib import Path
import sqlite3
import statistics
import subprocess
import tempfile
import time
import uuid

import psutil


def chat_window(pid):
    """Return only the visible synthetic chat window of the process we launched."""
    user32 = ctypes.windll.user32
    found = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def visit(hwnd, _):
        owner = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
        if owner.value == pid and user32.IsWindowVisible(hwnd):
            title = ctypes.create_unicode_buffer(128)
            user32.GetWindowTextW(hwnd, title, len(title))
            if 'LinyuBench' in title.value:
                found.append(hwnd)
        return True

    user32.EnumWindows(visit, 0)
    return found[0] if found else None


def measure(exe, records):
    peer = str(uuid.uuid4())
    with tempfile.TemporaryDirectory(prefix='linyu-bench-') as profile:
        root = Path(profile) / 'Linyu'
        root.mkdir()
        db = sqlite3.connect(root / 'chat.sqlite3')
        try:
            db.executescript('''
                CREATE TABLE peers(id TEXT PRIMARY KEY,name TEXT,addr TEXT,unread INTEGER DEFAULT 0);
                CREATE TABLE msgs(peer TEXT,id TEXT,mine INTEGER,text TEXT,status INTEGER,
                    stamp TEXT DEFAULT CURRENT_TIMESTAMP,PRIMARY KEY(peer,id,mine));
            ''')
            db.execute('INSERT INTO peers VALUES (?, ?, ?, 0)', (peer, 'LinyuBench', '127.0.0.1:1'))
            db.executemany('INSERT INTO msgs(peer,id,mine,text,status) VALUES (?,?,?,?,?)',
                           ((peer, str(uuid.uuid4()), i % 2, f'测试消息 / Test message {i}', 1)
                            for i in range(records)))
            db.commit()
        finally:
            db.close()
        child = subprocess.Popen([str(exe), '--chat', peer], env={**os.environ, 'LOCALAPPDATA': profile})
        try:
            deadline = time.monotonic() + 15
            while not chat_window(child.pid):
                if child.poll() is not None or time.monotonic() >= deadline:
                    raise RuntimeError('Test chat window did not open')
                time.sleep(0.05)
            time.sleep(5)
            process = psutil.Process(child.pid)
            samples = []
            for _ in range(15):
                time.sleep(1)
                if not chat_window(child.pid):
                    raise RuntimeError('Test window closed during sampling')
                m = process.memory_info()
                samples.append((m.wset / 2**20, m.private / 2**20))
            for label, values in zip(('working set', 'private bytes'), zip(*samples)):
                print(f'{records:5} rows | {label:13} | median {statistics.median(values):.1f} MiB'
                      f' | range {min(values):.1f}–{max(values):.1f} MiB', flush=True)
        finally:
            if child.poll() is None:
                hwnd = chat_window(child.pid)
                if hwnd:
                    ctypes.windll.user32.PostMessageW(hwnd, 0x0010, 0, 0)  # WM_CLOSE
                try:
                    child.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    child.terminate()
                    child.wait()


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('exe', type=Path)
    args = parser.parse_args()
    for rows in (0, 10000):
        measure(args.exe.resolve(strict=True), rows)
