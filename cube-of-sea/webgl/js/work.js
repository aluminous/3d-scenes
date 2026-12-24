// Long jobs are written as generators that pause every so often. They can then run in one go, or in
// small slices between frames, so that the scene keeps moving meanwhile.

/** Runs a job to its end. */
export function finish(job) {
  for (;;) {
    const { done, value } = job.next();
    if (done) return value;
  }
}

/** Runs a job in slices, with a break for the page after each. `slice` gives their length in milliseconds. */
export async function inSlices(job, slice = () => 6) {
  for (;;) {
    const until = performance.now() + slice();
    do {
      const { done, value } = job.next();
      if (done) return value;
    } while (performance.now() < until);
    await new Promise((r) => setTimeout(r, 10));
  }
}
