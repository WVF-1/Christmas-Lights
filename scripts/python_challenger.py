import csv, math, time, statistics

M = 0xFFFFFFFF
TAU = 2 * math.pi
FRAMES = 600
CHANCE = {5: 52428, 1: 39321}  # Gold, WarmWhite (every other color: 32768)

def hash16(a, b):
    h = ((a * 0x9E3779B1) & M) ^ ((b * 0x85EBCA6B) & M)
    h ^= h >> 15
    h = (h * 0x2C1B3C6D) & M
    h ^= h >> 12
    return h & 0xFFFF

def brightness(show, i, n, color, t):
    if show == 0:    # Twinkle
        return 1.0 if hash16(i, t) < CHANCE.get(color, 32768) else 0.25
    if show == 1:    # Chase
        return 1.0 if (i + t) % 3 == 0 else 0.15
    if show == 2:    # Fade
        return 0.1 + 0.9 * (0.5 + 0.5 * math.sin((t / 8.0 + i / n) * TAU))
    pos = (t % 40) / 40.0   # Shimmer
    d = i / n - pos
    return 0.15 + 0.85 * math.exp(-(d * d) / 0.01)

with open("out/street.csv", newline="") as f:
    bulbs = [(int(r["idx"]), int(r["count"]), int(r["color"]), int(r["burned"]), int(r["show"]))
             for r in csv.DictReader(f)]

def run():
    total = 0.0
    for t in range(FRAMES):
        for idx, count, color, burned, show in bulbs:
            if not burned:
                total += brightness(show, idx, count, color, t)
    return total

times, checksum = [], 0.0
for _ in range(3):
    t0 = time.perf_counter()
    checksum = run()
    times.append((time.perf_counter() - t0) * 1e3)
ms = statistics.median(times)
print(f"Python: {ms:.1f} ms for {FRAMES} frames x {len(bulbs)} bulbs (checksum {checksum:.3f})")
with open("out/python_timing.txt", "w") as f:
    f.write(f"python_ms {ms}\nchecksum {checksum}\n")