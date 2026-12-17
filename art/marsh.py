"""Cut the basin sound bank at 24 kHz. Source recordings are credited in assets/AUDIO.md."""

import numpy as np
from foley import RATE, ROOT, Take, band

TAU = np.pi * 2


def water(kind, j):
    a = Take(0.68, 952 + 31 * j + ord(kind[0]))
    rand = a.rng.uniform
    hoof = kind == "fordhoof"
    if kind != "splash":
        a.sample(
            ("ground" if hoof else "step") + str(j),
            0.82 if hoof else 0.45,
            rand(0.78, 1.08),
            75,
            1160,
            tail=0.087,
        )
    # A foot closes the cavity, then sheds increasingly fine droplets on lift.
    a.air(87, 487, 0.077, 0.023, 0.009, 0.052)
    a.air(350, 2480, 0.045, 0.057, 0.032, 0.069)
    a.air(770, 5350, 0.026, 0.098, 0.012, 0.097)
    a.grit(34, 0.038, 0.29)
    t = a.t[:2400]
    for _ in range(75):
        start = 0.014 + rand(0, 1) ** 2 * 0.38
        freq = rand(185, 1030) * (1 + start * 4)
        pulse = (
            np.sin(TAU * freq * t * (1 + rand(3, 14) * t))
            * np.minimum(1, t * 1200)
            * np.exp(-t * rand(70, 219))
        )
        a.put(pulse * rand(0.022, 0.14) * np.exp(-start * 5.2), start)
    return a.print(0.063, 0.13)


def deck(hoof, j):
    a = Take(0.46, 344 + j)
    a.sample(
        ("muffled" if hoof else "step") + str(j),
        0.62,
        0.92 + 0.046 * j,
        75,
        1950,
        tail=0.083,
    )
    a.sample("sunleaf", 0.15, 0.85, 120, 1430, 0.014, 0.066)
    a.air(118, 690, 0.055, 0.012, 0.003, 0.026)
    # The foot excites two short, damped modes of the hollow planks.
    for hz, level in [(124, 0.14), (311, 0.063)]:
        a.mix += (
            level
            * np.sin(TAU * hz * (1 + 0.025 * j) * a.t)
            * np.minimum(1, a.t * 330)
            * np.exp(-a.t * 23)
        )
    return a.print(0.064 if hoof else 0.048, 0.043)


def voice(kind, j):
    a = Take(1.16, 739 + j * 7 + len(kind))
    rand = a.rng.uniform
    t = a.t
    if kind in ("glaive", "brace"):
        if kind == "glaive":
            a.sample("swish", 0.61, rand(0.83, 0.98), 105, 3620, 0.022, 0.16)
            a.air(83, 710, 0.079, 0.127, 0.039, 0.058)
            a.sample("evade", 0.22, 0.81, 161, 2810, 0.049, 0.12)
        else:
            a.sample("parry", 0.29, 0.57, 313, 3800, tail=0.054)
            a.sample("sunleaf", 0.69, 0.67, 120, 1909, 0.05, 0.22)
            a.sample("step" + str(j), 0.52, 0.83, 90, 1207, 0.023, 0.073)
        return a.print(0.046, 0.16)
    alert = kind == "hiss"
    # Air passing through the throat breaks into pulses before the exhale.
    a.air(250, 1100, 0.088, 0.145, 0.05, 0.19)
    a.air(1280, 4410, 0.037, 0.27, 0.12, 0.17)
    a.air(420, 2650, 0.047, 0.39, 0.032, 0.13)
    rate = rand(22, 31)
    phase = TAU * rate * (t + 0.11 * np.sin(7 * t) / 7)
    a.mix *= 0.23 + 0.77 * (0.5 + 0.5 * np.sin(phase)) ** 2
    f = rand(71, 97) * (1 - 0.37 * t + (0.42 if alert else -0.14) * np.sin(5.1 * t))
    q = TAU * np.cumsum(f * (1 + 0.05 * np.sin(phase))) / RATE
    throat = band(np.tanh(2.4 * np.sin(q) + 0.73 * np.sin(q * 2.03)), 92, 690)
    a.mix += (
        0.094
        * throat
        * np.minimum(1, t * 11)
        * np.exp(-t * 4)
        * (0.57 + 0.43 * np.sin(phase))
    )
    if alert:
        a.air(1700, 6600, 0.028, 0.37, 0.11, 0.14)
    else:
        a.sample("hurt", 0.55, 0.61, 71, 850, tail=0.23)
        a.sample("ground" + str(j), 0.78, 0.61, 98, 1090, 0.32, 0.13)
    return a.print(0.06, 0.22)


def bell(small):
    a = Take(4.6 if small else 3.8, 461)
    a.sample("parry", 0.4, 0.57, 210, 3100, tail=0.079)
    a.sample("hit", 0.76, 0.69, 57, 750, tail=0.057)
    t = a.t
    hz = 293.66 if small else 109.99
    for ratio, gain, decay in [
        (0.5, 0.19, 1.4),
        (1, 0.34, 1.1),
        (1.003, 0.17, 1.2),
        (1.19, 0.12, 2.4),
        (1.49, 0.18, 2.15),
        (2.01, 0.22, 1.65),
        (2.69, 0.084, 3.8),
        (3.97, 0.055, 4.7),
        (5.32, 0.031, 7.3),
    ]:
        k = TAU * ratio * hz
        a.mix += (
            gain
            * np.sin(k * (t - 0.0007 * np.exp(-17 * t)))
            * np.exp(-decay * t)
            * np.minimum(1, t * (187 if small else 27))
        )
    return a.print(0.081, 0.35)


def grove(channel):
    a = Take(38, 849 + channel)
    a.sample("birds", 1, 0.77 + 0.042 * channel, 490, 6280, offset=1 + 11 * channel)
    a.mix *= 0.066 / a.mix.std()
    b = Take(38, 25)
    b.sample("wind", 1, 0.87, 127, 2070, offset=7 * channel)
    a.mix += b.mix * 0.046 / b.mix.std()
    rand = a.rng.uniform
    for _ in range(9):
        start = rand(0, 36)
        hz = rand(190, 432)
        t = a.t[:10320]
        for j in range(a.rng.integers(1, 4)):
            q = TAU * hz * (t - 0.61 * t * t + 0.004 * np.sin(35 * t))
            croak = (np.sin(q) + 0.32 * np.sin(q * 2.05)) * (
                0.62 + 0.38 * np.sin(t * 147)
            )
            a.put(
                croak * rand(0.027, 0.119) * np.minimum(1, t * 43) * np.exp(-9 * t),
                start + j * 0.32,
            )
    # Wrap the two-second tail over the opening with constant power.
    n = 2 * RATE
    w = np.arange(n) * np.pi / (2 * n)
    a.mix[:n] = a.mix[:n] * np.sin(w) + a.mix[-n:] * np.cos(w)
    return a.mix[:-n]


if __name__ == "__main__":
    with (ROOT / "assets/marsh.pcm").open("wb") as file:

        def save(name, data):
            file.write(name.encode().ljust(12, b" "))
            file.write(data.size.to_bytes(4, "little"))
            file.write(np.rint(data * 32767).astype("<i2").tobytes())

        for j in range(3):
            save("bootwood" + str(j), deck(False, j))
            save("hoofwood" + str(j), deck(True, j))
            for name in ("fordhoof", "fordboot", "splash"):
                save(name + str(j), water(name, j))
            for name in ("glaive", "brace", "hiss", "fall"):
                save(name + str(j), voice(name, j))
        save("gong", bell(False))
        save("chime", bell(True))
        l, r = grove(0), grove(1)
        save("marsh", np.column_stack([0.78 * l + 0.22 * r, 0.78 * r + 0.22 * l]))
