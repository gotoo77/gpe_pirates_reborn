#!/usr/bin/env python3
"""Deterministic original assets for Pirates Reborn P3.

The mission pack announced at /mnt/i/PIRATES-DEV-AUTONOME-02.zip was not
present in the execution environment. This script produces original,
license-free placeholder-quality assets with the same names and a documented
provenance, using only the Python standard library and Pillow.
"""
import math
import random
import struct
import wave
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
RATE = 44100
SECONDS = 17
N = RATE * SECONDS


def loop_fade(samples, fade):
    n = len(samples) - fade
    out = samples[:n]
    for i in range(fade):
        t = i / fade
        out[i] = samples[i] * t + samples[n + i] * (1.0 - t)
    return out


def write_wav(path, samples, peak=0.55):
    top = max(1e-9, max(abs(s) for s in samples))
    scale = peak * 32767.0 / top
    with wave.open(str(path), "wb") as f:
        f.setnchannels(1)
        f.setsampwidth(2)
        f.setframerate(RATE)
        f.writeframes(
            b"".join(
                struct.pack("<h", max(-32767, min(32767, int(s * scale))))
                for s in samples
            )
        )


def sea_ambience():
    rng = random.Random(1650)
    fade = RATE
    total = N + fade
    # Low-passed noise for rolling swell.
    lp = 0.0
    swell = []
    for i in range(total):
        t = i / RATE
        cutoff = 0.035 + 0.02 * (0.5 + 0.5 * math.sin(2 * math.pi * 0.07 * t))
        lp += (rng.uniform(-1, 1) - lp) * cutoff
        env = (
            0.55
            + 0.25 * math.sin(2 * math.pi * 0.085 * t + 0.4)
            + 0.15 * math.sin(2 * math.pi * 0.19 * t + 1.7)
            + 0.05 * math.sin(2 * math.pi * 0.31 * t)
        )
        swell.append(lp * env)
    # Breaking foam: short filtered hiss with attack/decay envelopes.
    foam = [0.0] * total
    hiss_lp = 0.0
    for i in range(total):
        t = i / RATE
        phase = (t % 4.25) / 4.25
        if phase < 0.34:
            a = math.sin(math.pi * phase / 0.34) ** 2
            hiss_lp += (rng.uniform(-1, 1) - hiss_lp) * 0.28
            foam[i] = hiss_lp * a * 0.35
        else:
            hiss_lp += (rng.uniform(-1, 1) - hiss_lp) * 0.28
    # Gentle low wind tone for continuity.
    mixed = []
    for i in range(total):
        t = i / RATE
        wind = 0.035 * math.sin(2 * math.pi * 0.11 * t) * math.sin(2 * math.pi * 0.043 * t + 1.1)
        mixed.append(swell[i] * 0.9 + foam[i] + wind)
    return loop_fade(mixed, fade)


def port_ambience():
    rng = random.Random(1730)
    fade = RATE
    total = N + fade
    lp = 0.0
    water = []
    for i in range(total):
        t = i / RATE
        lp += (rng.uniform(-1, 1) - lp) * 0.018
        lap = 0.5 + 0.5 * math.sin(2 * math.pi * 0.27 * t) * math.sin(2 * math.pi * 0.06 * t)
        water.append(lp * lap)
    events = [0.0] * total
    # Wooden creaks at the pier.
    for start in (1.6, 6.9, 12.4):
        base = rng.uniform(72, 96)
        for k in range(int(0.55 * RATE)):
            t = k / RATE
            env = math.sin(math.pi * min(1, t / 0.55)) ** 2
            freq = base * (1.0 + 0.12 * math.sin(2 * math.pi * 3.1 * t))
            events[int(start * RATE) + k] += 0.22 * env * math.sin(2 * math.pi * freq * t)
    # Distant gulls: two short descending calls.
    for start, f0 in ((3.4, 1180.0), (10.1, 1320.0), (15.0, 1240.0)):
        for k in range(int(0.32 * RATE)):
            t = k / RATE
            env = math.sin(math.pi * t / 0.32) ** 2
            freq = f0 * (1.0 - 0.25 * t / 0.32) + 25 * math.sin(2 * math.pi * 28 * t)
            events[int(start * RATE) + k] += 0.10 * env * math.sin(2 * math.pi * freq * t)
    # Soft brass buoy/bell tone.
    for start in (8.3,):
        for k in range(int(0.9 * RATE)):
            t = k / RATE
            env = math.exp(-3.2 * t)
            events[int(start * RATE) + k] += 0.12 * env * (
                math.sin(2 * math.pi * 440 * t) + 0.4 * math.sin(2 * math.pi * 880 * t)
            )
    mixed = [water[i] * 0.85 + events[i] for i in range(total)]
    return loop_fade(mixed, fade)


def port_brise_art():
    W, H = 192, 108
    img = Image.new("RGB", (W, H), (20, 62, 78))
    d = ImageDraw.Draw(img)
    rng = random.Random(1650)
    ink = (20, 38, 45)
    sea = (37, 77, 91)
    sea_hi = (62, 116, 126)
    foam = (156, 219, 205)
    paper = (227, 208, 170)
    sand = (232, 213, 158)
    brass = (188, 147, 84)
    wood = (73, 50, 39)
    wood_hi = (121, 82, 54)
    bordeaux = (119, 60, 55)
    green = (66, 111, 96)
    green_dark = (42, 80, 67)
    # Sky band and soft clouds.
    d.rectangle([0, 0, W, 28], fill=(224, 205, 166))
    d.rectangle([0, 0, W, 10], fill=(206, 178, 132))
    for cx, cy, cw in ((18, 14, 30), (86, 9, 34), (142, 17, 28)):
        d.rectangle([cx, cy, cx + cw, cy + 3], fill=(238, 224, 190))
        d.rectangle([cx + 4, cy - 2, cx + cw - 5, cy], fill=(238, 224, 190))
    # Distant island silhouettes.
    d.polygon([(0, 28), (40, 22), (72, 28), (0, 28)], fill=(38, 83, 76))
    d.polygon([(112, 28), (150, 21), (192, 28), (192, 28)], fill=(38, 83, 76))
    # Sea with horizontal glints.
    d.rectangle([0, 28, W, H], fill=sea)
    for _ in range(170):
        x = rng.randrange(0, W)
        y = rng.randrange(30, H)
        ln = rng.choice((2, 3, 4, 6))
        d.line([(x, y), (x + ln, y)], fill=sea_hi if rng.random() < 0.7 else (48, 95, 106))
    # Foam shoreline.
    d.polygon([(0, 62), (62, 58), (104, 68), (128, 82), (118, 92), (58, 88), (0, 94)], fill=green_dark)
    d.polygon([(0, 66), (58, 62), (98, 71), (118, 82), (112, 88), (54, 84), (0, 89)], fill=green)
    d.line([(0, 62), (62, 58), (104, 68), (128, 82)], fill=sand, width=3)
    d.line([(0, 64), (62, 60), (104, 70), (126, 83)], fill=foam)
    # Palms.
    for px, py in ((14, 66), (32, 61), (92, 70)):
        d.line([(px, py), (px + 3, py - 15)], fill=wood, width=2)
        for ang in range(0, 360, 45):
            rad = math.radians(ang)
            ex = px + 3 + int(math.cos(rad) * 10)
            ey = py - 15 + int(math.sin(rad) * 5)
            d.line([(px + 3, py - 15), (ex, ey)], fill=green_dark, width=2)
            d.line([(px + 3, py - 15), ((px + 3 + ex) // 2, (py - 15 + ey) // 2), ],
                   fill=(101, 145, 72), width=1)
    # Sugar warehouse (comptoir) with bordeaux roof.
    d.rectangle([26, 40, 104, 72], fill=paper)
    d.rectangle([26, 40, 104, 45], fill=(243, 232, 207))
    d.rectangle([26, 68, 104, 72], fill=(186, 168, 136))
    d.polygon([(20, 40), (65, 20), (110, 40)], fill=bordeaux)
    d.polygon([(20, 40), (65, 20), (110, 40)], outline=ink)
    d.line([(65, 20), (65, 40)], fill=(82, 41, 38), width=2)
    # Roof tiles.
    for yy in range(26, 40, 4):
        d.line([(40, yy), (90, yy)], fill=(142, 73, 62))
    # Windows and loading door.
    for wx in (34, 48, 84, 95):
        d.rectangle([wx, 48, wx + 5, 55], fill=ink)
        d.line([(wx, 51), (wx + 5, 51)], fill=brass)
    d.rectangle([62, 52, 76, 72], fill=wood)
    d.rectangle([64, 54, 74, 72], fill=wood_hi)
    d.line([(64, 54), (74, 72)], fill=wood)
    d.line([(74, 54), (64, 72)], fill=wood)
    # Flag on the comptoir.
    d.line([(65, 20), (65, 9)], fill=wood, width=1)
    d.polygon([(65, 9), (82, 13), (65, 17)], fill=(189, 66, 45))
    # Smaller annex / storehouse.
    d.rectangle([108, 52, 138, 72], fill=(212, 195, 161))
    d.polygon([(104, 52), (123, 42), (142, 52)], fill=(142, 73, 62))
    d.rectangle([118, 59, 127, 72], fill=ink)
    # Pier with posts.
    d.rectangle([84, 72, 176, 78], fill=wood)
    d.rectangle([84, 72, 176, 74], fill=wood_hi)
    for px in range(90, 177, 14):
        d.rectangle([px, 78, px + 3, 88], fill=(52, 34, 27))
        d.line([(px, 79), (px, 88)], fill=wood_hi)
    for px in range(84, 176, 8):
        d.line([(px, 76), (px + 5, 76)], fill=(52, 34, 27))
    # Sugar barrels and crates on the pier.
    for bx, by, bw, bh, col in (
        (108, 63, 9, 9, wood_hi),
        (119, 65, 8, 8, (144, 98, 60)),
        (129, 64, 9, 9, wood_hi),
        (140, 67, 8, 6, paper),
    ):
        d.rectangle([bx, by, bx + bw, by + bh], fill=col)
        d.line([(bx, by + 2), (bx + bw, by + 2)], fill=wood)
        d.line([(bx, by + bh - 2), (bx + bw, by + bh - 2)], fill=wood)
    # Moored two-masted ship near the pier.
    hull = [(126, 84), (146, 90), (166, 88), (172, 82), (158, 82), (138, 80)]
    d.polygon(hull, fill=wood)
    d.line([(126, 84), (146, 90), (166, 88), (172, 82)], fill=brass)
    d.line([(141, 81), (141, 58)], fill=wood)
    d.line([(155, 81), (155, 62)], fill=wood)
    d.polygon([(141, 60), (153, 73), (141, 76)], fill=paper)
    d.polygon([(155, 64), (166, 76), (155, 78)], fill=(238, 224, 190))
    d.line([(136, 63), (158, 63)], fill=wood)
    d.line([(136, 67), (158, 67)], fill=wood)
    d.line([(141, 58), (141, 52)], fill=wood)
    d.polygon([(141, 52), (150, 54), (141, 56)], fill=(189, 66, 45))
    # Foreground water reflections and foam.
    for _ in range(28):
        x = rng.randrange(110, 185)
        y = rng.randrange(88, H)
        ln = rng.choice((2, 3, 4))
        d.line([(x, y), (x + ln, y)], fill=foam if rng.random() < 0.25 else sea_hi)
    # Frame.
    d.rectangle([0, 0, W - 1, H - 1], outline=ink)
    d.rectangle([1, 1, W - 2, H - 2], outline=(90, 135, 139))
    return img


def main():
    audio_dir = ROOT / "assets" / "audio"
    art_dir = ROOT / "assets" / "art"
    audio_dir.mkdir(parents=True, exist_ok=True)
    art_dir.mkdir(parents=True, exist_ok=True)
    write_wav(audio_dir / "sea_ambience.wav", sea_ambience(), 0.50)
    write_wav(audio_dir / "port_ambience.wav", port_ambience(), 0.50)
    port_brise_art().save(art_dir / "port-brise.png")
    print("assets written")


if __name__ == "__main__":
    main()
