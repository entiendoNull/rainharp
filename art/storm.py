"""Revoice the procedural Vesper Vault effects for the open-air cistern."""

from pathlib import Path

import numpy as np
from scipy.signal import butter, fftconvolve, sosfilt

BASE = Path(__file__).resolve().parents[1]
DEMO = BASE.parent / "exact-rpg-demo" / "sound"
OUT = BASE / "assets" / "storm"
RATE = 24000
TAU = np.pi * 2


def band(x, lo, hi):
    return sosfilt(butter(2, [lo, hi], btype="bandpass", fs=RATE, output="sos"), x)


class Take:
    def __init__(self, ticks, seed):
        self.t = np.arange(ticks * (RATE // 60)) / RATE
        self.mix = np.zeros((len(self.t), 2))
        self.rng = np.random.default_rng(seed)

    def put(self, x, at=0, pan=0):
        i = round(at * RATE)
        x = x[: len(self.t) - i]
        self.mix[i : i + len(x)] += x[:, None] * np.sqrt([1 - pan, 1 + pan])

    def layer(self, name, gain, at=0, speed=1, pan=0, lo=31, hi=9700, reverse=False):
        x = np.fromfile(DEMO / f"{name}.pcm", "<i2") / 32768
        if reverse:
            x = x[::-1]
        x = np.interp(np.arange(0, len(x), speed), np.arange(len(x)), x)
        self.put(band(x, lo, hi) * gain, at, pan)

    def undertow(self, hz, gain, decay):
        # The upper harmonics keep the descending note audible on small speakers.
        t = self.t
        phase = TAU * (hz * t + 5.3 * (1 - np.exp(-28 * t)))
        wave = np.sin(phase) + 0.39 * np.sin(2 * phase) + 0.2 * np.sin(3 * phase)
        self.put(gain * wave * (1 - np.exp(-460 * t)) * np.exp(-t / decay))
        # The pressure front follows the initial crack. Give it a centred
        # fundamental and a shorter, ragged second octave.
        u = np.maximum(t - 0.021, 0)
        thump = TAU * (max(42, hz * 0.81) * u + 1.8 * (1 - np.exp(-21 * u)))
        air = band(self.rng.normal(size=len(t)), 55, 152)
        body = np.sin(thump) + 0.45 * np.sin(2 * thump) + 0.24 * air / air.std()
        self.put(
            gain * 1.29 * body * (1 - np.exp(-90 * u)) * np.exp(-u / (decay * 1.26))
        )

    def spray(self, start, gain):
        # The leading sheet breaks up into smaller, higher drops across the stereo field.
        t = self.t
        for sign in (-1, 1):
            foam = band(self.rng.normal(size=len(t)), 470, 5200)
            tail = np.exp(-3.8 * t) * (1 - np.exp(-32 * t))
            self.put(gain * foam * tail * 0.38, start, sign * 0.68)
        for i in range(83):
            age = self.rng.random() ** 1.7
            t = self.t[:1450]
            pitch = self.rng.uniform(490, 2900) * (0.77 + age)
            drop = np.sin(TAU * pitch * (t + 4.2 * t**2))
            env = (1 - np.exp(-1800 * t)) * np.exp(-t * self.rng.uniform(69, 251))
            pan = (-1) ** i * (0.12 + 0.79 * age)
            self.put(gain * drop * env * 0.26 * (1 - age), start + age * 0.86, pan)

    def print(self, name, peak, drive=1.55, wet=0.2, fade=0.14):
        # Early stone returns on opposite sides, then a diffuse wash under the spray.
        mono = self.mix.mean(axis=1)
        for channel, delay in enumerate([0.041, 0.063]):
            t = np.arange(RATE) / RATE
            impulse = band(self.rng.normal(size=len(t)), 180, 4000)
            impulse *= (t > delay) * np.exp(-5.4 * t)
            impulse /= np.linalg.norm(impulse)
            impulse[round(RATE * delay)] += 0.76
            impulse[round(RATE * (0.198 - delay))] += 0.49
            self.mix[:, channel] += wet * fftconvolve(mono, impulse)[: len(mono)]
        audio = np.tanh(self.mix * drive)
        audio *= peak / np.max(np.abs(audio))
        audio *= np.clip((self.t[-1] - self.t) / fade, 0, 1)[:, None] ** 2
        audio *= np.clip(self.t * 4100, 0, 1)[:, None]
        assert np.isfinite(audio).all()
        (audio * 32767).round().astype("<i2").tofile(OUT / f"{name}.pcm")
        print(name, f"peak {abs(audio).max():.2f} rms {np.mean(audio**2) ** 0.5:.3f}")


def charge(name, ticks, peak):
    a = Take(ticks, 461)
    t = a.t
    u = t / t[-1]
    a.layer("explosion-charge", 0.68, speed=0.46 / t[-1])
    a.layer("fireball-launch", 0.33, speed=0.448 / t[-1], reverse=True, lo=180)
    for pan in (-0.63, 0.63):
        hz = 146.83 + pan
        a.put(
            0.19 * np.sin(TAU * hz * t * (0.64 + 0.45 * u)) * np.sin(np.pi * u), pan=pan
        )
    a.put(0.27 * np.sin(TAU * t * (44 + 24 * u)) * np.sin(np.pi * u))
    # A short pocket of silence separates intake and impact.
    a.mix *= np.clip((0.965 - u) * 13, 0, 1)[:, None]
    a.print(name, peak, wet=0.06, fade=0.034)


def impact(name, heavy=False):
    a = Take(137 if heavy else 100, 362 + int(heavy))
    a.layer("lightning-discharge", 0.69, speed=0.81 if heavy else 1.12)
    a.layer("fireball-impact" if heavy else "burst-impact", 0.67, 0.007, hi=1600)
    a.layer("hail-impact", 0.59, 0.012, lo=370)
    a.undertow(36.71 if heavy else 55.0, 0.42, 0.245)
    for i, t in enumerate([0.063, 0.104, 0.19, 0.31]):
        a.layer(
            f"hail-stone-{i + 1}",
            0.39 - 0.064 * i,
            t,
            0.88 + i * 0.117,
            (-1) ** i * 0.72,
            lo=530,
        )
    if heavy:
        a.layer("bomb-contact", 0.52, 0.152, speed=0.94, lo=70)
        a.layer("lightning-contact", 0.36, 0.19, speed=0.68, lo=800)
        for hz, pan in [(146.83, -0.5), (220, 0.4), (293.66, 0.6)]:
            a.put(0.083 * np.sin(TAU * hz * a.t) * np.exp(-1.85 * a.t), 0.24, pan)
    a.spray(0.115, 0.39)
    a.print(name, 0.94 if heavy else 0.88, wet=0.29)


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    charge("gather", 18, 0.6)
    charge("swell", 36, 0.72)
    impact("break")
    impact("release", True)

    a = Take(107, 62)
    a.layer("lightning-contact", 0.83)
    a.layer("lightning-discharge", 0.57, speed=0.74)
    a.layer("burst-impact", 0.68, 0.027, lo=69)
    a.layer("lightning-contact", 0.37, 0.153, speed=1.18, pan=-0.52, lo=850)
    a.undertow(49, 0.42, 0.25)
    a.spray(0.072, 0.72)
    a.print("storm", 0.94, wet=0.25)

    a = Take(77, 471)
    a.layer("fireball-launch", 0.59, speed=1.16)
    a.layer("explosion-charge", 0.46, 0.027, speed=0.78, hi=840)
    a.undertow(64.0, 0.32, 0.114)
    a.spray(0.056, 0.087)
    a.print("ward", 0.64)

    a = Take(79, 267)
    a.layer("hail-impact", 0.65)
    a.layer("lightning-discharge", 0.5, 0.003, speed=1.28)
    a.layer("bomb-contact", 0.53, 0.012, speed=1.41, hi=1500)
    a.undertow(73.42, 0.48, 0.17)
    a.spray(0.025, 0.51)
    a.print("deflect", 0.84, wet=0.3)
