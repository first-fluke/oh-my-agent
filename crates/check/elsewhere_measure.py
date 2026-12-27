"""Runs a program and says how long it took, and how much memory it had at most together with every program that it started. Windows, macOS and Linux."""
import contextlib
import dataclasses
import os
import subprocess
import tempfile
import threading
import time


@dataclasses.dataclass
class Done:
    code: int  # None when it was ended after `limit` seconds
    out: bytes
    err: bytes
    ms: int
    mb: int


def run(command, text, folder, limit):
    """`text` is its input. Input and output are files, so nobody has to read while it works."""
    with tempfile.TemporaryFile() as given, tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        given.write(text)
        given.seek(0)
        code, ms, mb = _run(command, {"stdin": given, "stdout": out, "stderr": err, "cwd": folder}, limit)
        for file in (out, err):
            file.seek(0)
        return Done(code, out.read(), err.read(), ms, mb)


def _ms(begin):
    return round((time.monotonic() - begin) * 1000)


if os.name == "nt":
    import ctypes
    from ctypes import wintypes

    _kernel, _nt = ctypes.WinDLL("kernel32", use_last_error=True), ctypes.WinDLL("ntdll")
    _kernel.CreateJobObjectW.restype = wintypes.HANDLE
    _kernel.CreateJobObjectW.argtypes = [ctypes.c_void_p, wintypes.LPCWSTR]
    _kernel.AssignProcessToJobObject.argtypes = [wintypes.HANDLE, wintypes.HANDLE]
    _kernel.SetInformationJobObject.argtypes = [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD]
    _kernel.QueryInformationJobObject.argtypes = [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD, ctypes.c_void_p]
    _kernel.TerminateJobObject.argtypes = [wintypes.HANDLE, wintypes.UINT]
    _kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    _nt.NtResumeProcess.argtypes = [wintypes.HANDLE]

    class _Limits(ctypes.Structure):
        """JOBOBJECT_EXTENDED_LIMIT_INFORMATION"""
        _fields_ = [("times", ctypes.c_int64 * 2), ("flags", wintypes.DWORD), ("sizes", ctypes.c_size_t * 2), ("processes", wintypes.DWORD),
                    ("affinity", ctypes.c_size_t), ("classes", wintypes.DWORD * 2), ("io", ctypes.c_uint64 * 6), ("most", ctypes.c_size_t * 2),
                    ("peak_of_one", ctypes.c_size_t), ("peak_of_all", ctypes.c_size_t)]

    _EXTENDED_LIMITS, _KILL_ON_CLOSE, _SUSPENDED = 9, 0x2000, 0x4

    def _run(command, streams, limit):
        """The system counts a job as a whole: all that a process starts belongs to it."""
        limits, size = _Limits(flags=_KILL_ON_CLOSE), ctypes.sizeof(_Limits)
        job = _kernel.CreateJobObjectW(None, None)
        try:
            _checked(job and _kernel.SetInformationJobObject(job, _EXTENDED_LIMITS, ctypes.byref(limits), size))
            begin = time.monotonic()
            process = subprocess.Popen(command, creationflags=_SUSPENDED, **streams)
            try:
                _checked(_kernel.AssignProcessToJobObject(job, int(process._handle)))
            except OSError:
                process.kill()
                raise
            _nt.NtResumeProcess(int(process._handle))
            try:
                code = process.wait(limit)
            except subprocess.TimeoutExpired:
                code = None
                _kernel.TerminateJobObject(job, 1)
                process.wait()
            ms = _ms(begin)
            _checked(_kernel.QueryInformationJobObject(job, _EXTENDED_LIMITS, ctypes.byref(limits), size, None))
            return code, ms, limits.peak_of_all >> 20
        finally:
            _kernel.CloseHandle(job)

    def _checked(result):
        if not result:
            raise ctypes.WinError(ctypes.get_last_error())
else:
    import signal
    import sys

    def _tree_kb(root):
        """What a process and all below it have now"""
        listed = subprocess.run(["ps", "-axo", "pid=,ppid=,rss="], capture_output=True, text=True).stdout
        below, has = {}, {}
        for row in listed.splitlines():
            process, parent, has[process] = map(int, row.split())
            below.setdefault(parent, []).append(process)
        todo, sum_kb = [root], 0
        while todo:
            process = todo.pop()
            sum_kb += has.get(process, 0)
            todo += below.get(process, ())
        return sum_kb

    def _run(command, streams, limit):
        """The system knows the most that one process had. For several at once somebody has to look again and again."""
        begin, over, most, late = time.monotonic(), threading.Event(), [0], []
        process = subprocess.Popen(command, start_new_session=True, **streams)  # so that all of it can be ended together

        def look():
            while not over.wait(0.1):
                most[0] = max(most[0], _tree_kb(process.pid))
                if time.monotonic() - begin > limit and not late:
                    late.append(True)
                    with contextlib.suppress(OSError):  # It can end by itself in this moment.
                        os.killpg(process.pid, signal.SIGKILL)
        watch = threading.Thread(target=look, daemon=True)
        watch.start()
        _, status, usage = os.wait4(process.pid, 0)
        ms = _ms(begin)
        over.set()
        watch.join()
        process.returncode = -signal.SIGKILL if late else os.waitstatus_to_exitcode(status)
        own_kb = usage.ru_maxrss // 1024 if sys.platform == "darwin" else usage.ru_maxrss
        return None if late else process.returncode, ms, max(own_kb, most[0]) >> 10
