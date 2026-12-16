"""Eight bars of drums for Rainharp. Kit adapted from exact-rpg-demo/sound/studio/drum_variants.py."""

from pathlib import Path

import numpy as np
from scipy import signal

R = 48000
beat = 60 / 108
length = round(R * beat * 32)


def noise(rng, count, lo, hi):
    f = np.fft.rfftfreq(count, 1 / R)
    resp = (1 / np.sqrt(1 + (f / hi) ** 2)) * ((f / lo) / np.sqrt(1 + (f / lo) ** 2))
    x = np.fft.irfft(
        (rng.normal(size=f.size) + 1j * rng.normal(size=f.size)) * resp, count
    )
    return x / np.abs(x).max() * 0.6


def render():
    rng = np.random.default_rng(143)
    left = np.zeros(length)
    right = np.zeros(length)

    def hit(when, pan, gain, kind, offset=0.0):
        tuning, duration, decay, top = {
            "floor": (50, 1.25, 4.5, 0.27),
            "hide": (83, 0.92, 6.7, 0.66),
            "rim": (123, 0.58, 12.5, 0.84),
        }[kind]
        count = round(R * duration)
        start = round((when * beat + offset) * R)
        skin = noise(rng, count, 75, 1100)
        stick = noise(rng, count, 220, 3100)
        base = tuning * rng.uniform(0.93, 1.07)
        strike = rng.uniform(0.92, 1.08)
        t = np.arange(count) / R
        env = np.minimum(
            1.0, np.minimum(t * 1350, (count - 1 - np.arange(count)) / (0.13 * R))
        )
        phase = 2 * np.pi * base * (t + 0.18 * (1 - np.exp(-54 * t)) / 54)
        head = (
            0.67 * np.sin(phase) * np.exp(-decay * t)
            + 0.36 * np.sin(1.60 * phase) * np.exp(-(decay + 3.8) * t)
            + 0.23 * np.sin(2.14 * phase) * np.exp(-(decay + 12.0) * t)
            + 0.14 * np.sin(3.43 * phase) * np.exp(-(decay + 22.0) * t)
        )
        wood = 0.17 * np.sin(4.79 * phase) * np.exp(-39 * t)
        contact = (
            top
            * strike
            * (0.74 * skin * np.exp(-15 * t) + 0.72 * stick * np.exp(-48 * t))
        )
        sample = gain * env * (head + wood + contact)
        idx = (start + np.arange(count)) % length
        np.add.at(left, idx, sample * np.sqrt(0.5 - 0.40 * pan))
        np.add.at(right, idx, sample * np.sqrt(0.5 + 0.40 * pan))

    for e in drums(rng):
        hit(*e)
    taps = [
        (round(s * R), g)
        for s, g in (
            (0.033, 0.13),
            (0.079, 0.09),
            (0.145, 0.08),
            (0.203, 0.07),
            (0.315, 0.042),
        )
    ]
    wl = left + sum(np.roll(right, d) * g for d, g in taps)
    wr = right + sum(np.roll(left, d) * g for d, g in taps)
    return np.tanh(wl * 1.42), np.tanh(wr * 1.42)


def drums(rng):
    # Floor calls, hide replies. Give the first strike after a rest extra space.
    floor = [
        [(0, 1.05), (1.5, 0.74), (2.5, 0.91)],
        [(0, 1.0), (0.75, 0.38), (1.5, 0.7), (2, 0.97), (3.5, 0.67)],
        [(0, 1.0), (1.5, 0.75), (2.5, 0.91), (3.25, 0.36)],
        [(0, 1.04), (1.5, 0.71), (2, 0.93), (3, 0.78)],
        [(0, 1.03), (0.75, 0.42), (1.5, 0.83), (2.5, 0.95), (3.5, 0.61)],
        [(0, 1.0), (1.0, 0.53), (1.5, 0.73), (2.0, 0.99), (3.25, 0.76)],
        [(0, 1.07), (0.75, 0.5), (1.5, 0.85), (2.5, 0.91), (3.5, 0.68)],
        [(0, 1.03), (0.75, 0.48), (1.5, 0.74), (2.0, 0.93), (3.0, 1.02)],
    ]
    answer = [
        [(1, 0.58), (2, 0.63), (3.5, 0.64), (3.75, 0.41)],
        [(0.5, 0.4), (1, 0.51), (2.5, 0.61), (2.75, 0.38), (3, 0.66)],
        [(0.5, 0.4), (1, 0.62), (2, 0.55), (3.5, 0.63), (3.75, 0.45)],
        [
            (0.5, 0.55),
            (1, 0.45),
            (2.5, 0.36),
            (2.75, 0.47),
            (3.25, 0.42),
            (3.5, 0.71),
            (3.75, 0.57),
        ],
        [(0.5, 0.42), (1.0, 0.61), (2, 0.52), (2.25, 0.38), (3, 0.65), (3.75, 0.43)],
        [(0.5, 0.51), (0.75, 0.36), (2.5, 0.68), (2.75, 0.41), (3.0, 0.5), (3.5, 0.57)],
        [
            (0.5, 0.56),
            (1, 0.41),
            (1.25, 0.32),
            (2, 0.59),
            (3, 0.63),
            (3.25, 0.52),
            (3.75, 0.6),
        ],
        [
            (0.5, 0.4),
            (1.0, 0.56),
            (1.25, 0.47),
            (2.25, 0.42),
            (2.5, 0.59),
            (2.75, 0.67),
            (3, 0.78),
        ],
    ]
    for b in range(8):
        for off, g in floor[b]:
            beat = 4 * b + off
            yield beat, -0.08, g, "floor", rng.uniform(-0.005, 0.005)
            if g > 0.82:
                yield beat, 0.48, 0.56 * g, "hide", rng.uniform(0.011, 0.020)
                yield beat, -0.57, 0.35 * g, "rim", rng.uniform(0.002, 0.012)
            if off == 0 or g > 0.93:
                yield beat, -0.49, 0.47 * g, "hide", rng.uniform(-0.019, -0.01)
        for j, (off, g) in enumerate(answer[b]):
            beat = 4 * b + off
            pan = (-0.58, 0.63)[(b + j) % 2]
            yield beat, pan, g, "hide", rng.uniform(-0.01, 0.01)
            if g > 0.54:
                yield beat, -0.85 * pan, 0.44 * g, "rim", rng.uniform(0.009, 0.021)
        if b % 2 == 0:
            yield b * 4 + 1.75, 0.32, 0.28, "floor", 0.007


left, right = render()
x = np.stack([left, right], 1)


def band(x, edge):
    return signal.sosfiltfilt(
        signal.butter(2, edge, fs=R, output="sos"), np.tile(x, (3, 1)), axis=0
    )[len(x) : 2 * len(x)]


# Emphasise the stroke on small speakers without clipping its bass.
body = band(x, 180) - band(x, 77)
attack = x - band(x, 270)
x = x + 0.17 * body + 0.48 * attack

pcm = (x * (0.85 / abs(x).max()) * 32767).round().astype("<i2")
(Path(__file__).resolve().parents[1] / "assets/drums.pcm").write_bytes(pcm.tobytes())
