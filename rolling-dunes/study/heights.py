"""Draws study/heights.png from the numbers in heights.md."""
import sys
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np

INK, SOFT, GRID = "#191919", "#666666", "#e6e6e6"
BEFORE, AFTER, REAL = "#f47230", "#257de0", "#00b894"
plt.rcParams.update({"font.family": "DejaVu Sans", "font.size": 11, "text.color": INK, "axes.labelcolor": SOFT,
                     "xtick.color": SOFT, "ytick.color": SOFT, "axes.edgecolor": GRID})

# the small ones: the height that half of the land exceeds, in squares of 2 km, from 1 m laser scans
small = ["16–\n32", "32–\n64", "64–\n128", "128–\n256"]
scans = np.array([[0.63, 1.51, 3.00, 5.17], [0.93, 2.04, 3.31, 4.39], [0.93, 1.70, 2.07, 2.54], [0.56, 1.72, 4.40, 9.00],
                  [0.67, 1.88, 4.45, 7.78], [0.73, 1.92, 4.04, 7.18], [0.68, 1.83, 4.22, 7.86]])
was, now = [0.14, 0.64, 2.22, 7.06], [0.43, 1.21, 3.05, 7.72]
# the large ones: the mean over a whole dune field, from 30 m radar heights
large = ["64–\n128", "128–\n256", "256–\n512", "512–\n1024", "1024–\n2048", "2048–\n4096"]
stars = [2.9, 6.2, 14.0, 26.2, 40.3, 38.4]
was_l, now_l = [2.7, 6.3, 15.7, 31.4, 43.9, 39.0], [3.2, 6.7, 16.0, 31.6, 44.1, 39.2]

fig, (a, b) = plt.subplots(1, 2, figsize=(11, 4.7), dpi=150, gridspec_kw={"width_ratios": [1, 1.25], "wspace": 0.16})
def line(ax, v, color, **more):
    ax.plot(range(len(v)), v, color=color, lw=2, marker="o", ms=7, mec="white", mew=1.5, **more)
a.fill_between(range(4), scans.min(0), scans.max(0), color=REAL, alpha=0.22, lw=0, label="Real dunes")
line(a, was, BEFORE, label="Scene before")
line(a, now, AFTER, label="Scene now")
line(b, stars, REAL, label="Real star dunes, Namib")
line(b, was_l, BEFORE)
line(b, now_l, AFTER)
a.annotate("real", (1, 1.7), (0.93, 1.6), color=SOFT, fontsize=10)
a.annotate("before", (0, was[0]), (0.12, 0.125), color=SOFT, fontsize=10)
a.annotate("now", (0, now[0]), (0.16, 0.42), color=SOFT, fontsize=10)
b.annotate("all three lie together", (2, 15), (2.25, 11.5), color=SOFT, fontsize=10)
for ax, names, title in ((a, small, "Small dunes were far too low"), (b, large, "Large dunes were right, and stay")):
    ax.set_yscale("log")
    ax.set_xticks(range(len(names)), names)
    ax.set_xlim(-0.25, len(names) - 0.75)
    ax.grid(axis="y", color=GRID, lw=0.8)
    ax.set_axisbelow(True)
    ax.minorticks_off()
    ax.tick_params(length=0)
    for side in ("top", "right", "left"):
        ax.spines[side].set_visible(False)
    ax.set_title(title, loc="left", fontsize=13, color=INK, pad=12)
    ax.set_xlabel("Size: meters from one dune to the next", labelpad=8)
a.set_yticks([0.1, 0.3, 1, 3, 10], ["0.1", "0.3", "1", "3", "10"])
a.set_ylim(0.1, 11)
a.set_ylabel("Height, m")
b.set_yticks([1, 3, 10, 30, 100], ["1", "3", "10", "30", "100"])
b.set_ylim(1, 110)
hs, ns = a.get_legend_handles_labels()
h2, n2 = b.get_legend_handles_labels()
fig.legend([hs[1], hs[2], hs[0], h2[0]], ["Scene before", "Scene now", "Real dunes, lowest to highest of seven squares", "Real star dunes (Namib)"],
           loc="lower center", ncol=4, frameon=False, fontsize=10, bbox_to_anchor=(0.5, -0.11))
fig.savefig(sys.argv[1] if len(sys.argv) > 1 else "heights.png", bbox_inches="tight", facecolor="white")
