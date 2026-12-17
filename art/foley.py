"""Build the contact bank from the credited recordings. See assets/AUDIO.md."""

from pathlib import Path

import numpy as np
from scipy.signal import butter, fftconvolve, sosfilt

RATE = 24000
ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets/foley.pcm"
TAKES = ROOT.parent / "rimewatch/assets/audio"
TACK = ROOT / "art/tack"


def band(data, lo, hi):
    return sosfilt(butter(2, [lo, hi], btype="bandpass", fs=RATE, output="sos"), data)


class Take:
    def __init__(self, length, seed, folder=TAKES):
        self.folder = folder
        self.t = np.arange(round(length * RATE)) / RATE
        self.mix = np.zeros_like(self.t)
        self.rng = np.random.default_rng(seed)

    def put(self, y, at=0):
        i = round(at * RATE)
        self.mix[i : i + len(y)] += y[: len(self.mix) - i]

    def sample(self, name, level, speed=1.0, lo=60, hi=6810, at=0, tail=0, offset=0):
        a = np.fromfile(self.folder / (name + ".pcm"), "<i2") / 32768
        a = np.interp(
            np.arange(round(offset * RATE), len(a), speed), np.arange(len(a)), a
        )
        a = band(a, lo, hi)
        if tail:
            a *= np.exp(-np.arange(len(a)) / (RATE * tail))
        self.put(a * level, at)

    def air(self, lo, hi, level, peak, attack, decay):
        n = band(self.rng.normal(size=len(self.t)), lo, hi)
        env = np.exp(np.minimum((self.t - peak) / attack, (peak - self.t) / decay))
        self.mix += level * n * env / n.std()

    def grit(self, n, level, span):
        rand = self.rng.uniform
        for _ in range(n):
            start = rand(0.008, span)
            self.air(
                rand(350, 1600),
                rand(1800, 4900),
                level * rand(0.2, 1) * (1 - start / span),
                start,
                0.001,
                rand(0.003, 0.018),
            )

    def print(self, level, room=0.07):
        t = self.t
        ir = band(self.rng.normal(size=len(t)), 140, 3500) * np.exp(-t / 0.093)
        ir[t < 0.026] = 0
        wet = fftconvolve(self.mix, ir / np.linalg.norm(ir))[: len(t)]
        x = self.mix + wet * room
        x *= np.minimum(1, t / 0.0013) * np.clip((t[-1] - t) / 0.042, 0, 1)
        return x * min(0.86 / np.max(abs(x)), level / np.std(x))


def step(leg, floor, j):
    a = Take(0.46, 260 + j * 89)
    speed = [0.93, 1.04, 0.98][j]
    if leg == "hoof":
        base = {
            "stone": "muffled",
            "ice": "muffled",
            "dirt": "ground",
            "grass": "grass",
            "water": "ground",
        }[floor]
        a.sample(base + str(j), 1, 0.94, 68, 3850 if floor == "stone" else 2610)
    else:
        boot = f"step{j}"
        a.sample(boot, 0.89, speed, 108, 1490, tail=0.136)
        a.sample("sunleaf", 0.18, speed, 205, 1570, 0.016, 0.105)
        a.air(240, 1980, 0.033, 0.081, 0.028, 0.052)
    if floor == "grass":
        a.mix = band(a.mix, 95, 1480)
        a.air(513, 2560, 0.032, 0.076, 0.031, 0.054)
        a.grit(37, 0.034, 0.20)
    if floor == "dirt":
        a.grit(24, 0.046, 0.146)
        a.air(183, 1395, 0.048, 0.045, 0.009, 0.038)
    if floor == "ice":
        # Short shear at the sole, then smaller fractures as weight rolls off.
        a.mix *= 0.64
        a.air(210, 838, 0.085, 0.024, 0.009, 0.051)
        a.air(1020, 5250, 0.039, 0.029, 0.008, 0.045)
        a.grit(31, 0.089, 0.092)
        a.grit(10, 0.040, 0.18)
        for t in (0.014, 0.042, 0.109 + j * 0.008):
            a.air(432, 3690, 0.131, t, 0.001, 0.005)
    if floor == "water":
        a.mix *= 0.51
        a.air(168, 930, 0.162, 0.024, 0.009, 0.056)
        a.air(601, 3970, 0.086, 0.086, 0.021, 0.081)
        a.grit(52, 0.128, 0.31)
        for _ in range(21):
            t = a.rng.uniform(0.012, 0.319)
            a.air(
                a.rng.uniform(180, 720),
                a.rng.uniform(815, 3150),
                0.089 * (1 - t / 0.32),
                t,
                0.002,
                0.009,
            )
    return a.print(
        0.091 if leg == "boot" else 0.082, 0.135 if floor == "stone" else 0.032
    )


def creature(name, j):
    approach = name == "snarl"
    a = Take(1.48 if approach else 0.76, 3298 + j * 71)
    t = a.t
    if name == "tread":
        a.sample("ground" + str(j), 0.47, 0.69, 50, 1820)
        a.air(42, 105, 0.24, 0.031, 0.014, 0.079)
        a.air(167, 1270, 0.046, 0.018, 0.005, 0.049)
        return a.print(0.078)
    # Uneven glottal pulses drive the chest and throat together. Keep the
    # inhaled rasp above them so the tell survives on laptop speakers.
    u = t / t[-1]
    pressure = np.sin(np.pi * u ** (0.78 if approach else 0.49)) ** 1.65
    f = (36 + 21 * pressure if approach else 41 + 32 * (1 - u)) + j * 2.2
    f += 3.6 * np.sin(45 * t + 0.7 * j) + 2.4 * np.sin(t * 19)
    phase = np.cumsum(f) * (2 * np.pi / RATE)
    breath = a.rng.normal(size=len(t))
    pulses = np.maximum(0, np.cos(phase)) ** 5 * (1 + 0.62 * breath)
    throat = band(pulses, 165, 418) + 0.51 * band(pulses, 692, 1380)
    chest = np.sin(phase) + 0.55 * np.sin(phase * 2 + 0.3)
    a.mix += pressure * (0.27 * chest + 0.87 * throat)
    a.air(83, 242, 0.092, t[-1] * 0.37, 0.1, 0.24)
    a.air(466, 2480, 0.039, 0.19 if approach else 0.074, 0.037, 0.21)
    return a.print(0.15, 0.16)


def tack(name, j):
    a = Take(0.42, 740 + j, TACK)
    speed = (0.94, 1.03, 0.98)[j]
    leather = "handleSmallLeather2" if j == 1 else "handleSmallLeather"
    if name == "stirrup":
        # Cut the buckle down to the first, damped contact with the sole.
        a.sample("beltHandle1", 0.46, speed, 180, 3150, offset=0.105, tail=0.025)
        a.sample(leather, 0.74, speed, 92, 1750, offset=0.082, tail=0.063)
        return a.print(0.045, room=0.012)
    if name == "strap":
        a.sample(leather, 1, 0.79 * speed, 105, 2900, offset=0.045)
        a.sample("cloth4", 0.24, speed, 220, 2050, at=0.035)
        return a.print(0.060, room=0.02)
    if name == "saddle":
        # A single padded impact, followed by the leather settling.
        a.sample("dropLeather", 1, 0.76 * speed, 58, 1580, offset=0.077)
        a.sample(leather, 0.67, speed, 115, 2450, at=0.057, offset=0.03)
        return a.print(0.077, room=0.024)
    a.sample("cloth2" if j == 0 else "cloth4", 1, speed, 250, 3600, offset=0.015)
    return a.print(0.058, room=0.018)


def blow(name, j):
    if name in ("snarl", "lunge", "tread"):
        return creature(name, j)
    a = Take(0.86, 5827 + 53 * j)
    speed = [0.95, 1.0, 1.056][j]
    if name in ("slash", "rake", "cleave"):
        peak = {"slash": 0.081, "cleave": 0.122, "rake": 0.094}[name]
        a.sample("swish", 0.57, speed * 0.053 / peak, 85, 4120)
        a.air(64, 355, 0.146, peak, 0.027, 0.039)
        a.air(540, 3720, 0.082, peak + 0.009, 0.024, 0.044)
        if name == "rake":
            a.air(49, 126, 0.203, peak, 0.036, 0.088)
            a.sample("evade", 0.35, 0.96, 68, 950)
        return a.print(0.111)
    if name in ("crush", "flesh"):
        heavy = name == "crush"
        a.sample(
            "hurt" if heavy else "hit", 0.82, speed * 0.81 if heavy else speed, 54, 4800
        )
        a.sample("crack", 0.34 if heavy else 0.15, speed, 55, 1740, 0.005)
        a.air(
            44, 119, 0.196 if heavy else 0.089, 0.015, 0.006, 0.096 if heavy else 0.049
        )
        if heavy:
            t = np.maximum(0, a.t - 0.034)
            wave = 2 * np.pi * (47 * t + 1.75 * (1 - np.exp(-15 * t)))
            a.mix += (
                0.39
                * (np.sin(wave) + 0.31 * np.sin(2 * wave))
                * (1 - np.exp(-76 * t))
                * np.exp(-6 * t)
            )
        a.grit(11, 0.041, 0.09)
    elif name in ("wood", "rock"):
        a.sample(
            "sunleaf" if name == "wood" else "crack",
            0.75,
            1.08 * speed,
            69,
            3620,
            tail=0.21,
        )
        a.air(103, 347 if name == "wood" else 951, 0.161, 0.011, 0.003, 0.026)
        a.grit(36 if name == "rock" else 6, 0.107, 0.166)
    else:
        # A muffled plate or guard stops the blow. Cut off the latch before it rings.
        if name == "block":
            a.sample("parry", 0.88, speed, 40, 3840)
            a.air(49, 184, 0.177, 0.019, 0.01, 0.067)
        elif name == "armor":
            a.sample("hit", 0.72, speed, 95, 4900)
            a.sample("sunleaf", 0.4, speed, 223, 2610, 0.005, 0.135)
        else:
            a.sample("crack", 0.75, speed * 1.41, 77, 2800, tail=0.15)
            a.air(798, 4800, 0.149, 0.007, 0.002, 0.023)
        a.sample("dawn", 0.49, speed * 1.07, 570, 4800, 0.005, 0.031, 0.18)
        a.grit(13, 0.074, 0.067)
    return a.print(0.173 if name == "crush" else 0.123, 0.14)


if __name__ == "__main__":
    with OUT.open("wb") as file:
        for name in [
            "snarl",
            "lunge",
            "tread",
            "slash",
            "cleave",
            "rake",
            "flesh",
            "crush",
            "wood",
            "rock",
            "armor",
            "block",
            "clash",
            "strap",
            "stirrup",
            "saddle",
            "rustle",
        ] + [
            leg + surface
            for leg in ("boot", "hoof")
            for surface in ("grass", "dirt", "stone", "water", "ice")
        ]:
            for j in range(3):
                take = (
                    step(name[:4], name[4:], j)
                    if name.startswith(("hoof", "boot"))
                    else tack(name, j)
                    if name in ("strap", "stirrup", "saddle", "rustle")
                    else blow(name, j)
                )
                file.write((name + str(j)).encode().ljust(12, b" "))
                file.write(len(take).to_bytes(4, "little"))
                file.write((take * 32767).round().astype("<i2").tobytes())
