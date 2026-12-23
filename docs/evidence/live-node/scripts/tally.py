# Count the shadow comparisons ("op Type" lines on a fifo), so that a long run needs no huge log.
import collections, json, os, sys, time
fifo, out = sys.argv[1:]
fd = os.open(fifo, os.O_RDWR)
f = os.fdopen(fd, 'rb', buffering=1 << 20)
counts, last = collections.Counter(), 0
for line in iter(f.readline, b''):
    counts[line.strip().decode()] += 1
    if time.time() - last > 10:
        last = time.time()
        json.dump({'t': last, 'counts': counts}, open(out + '.new', 'w'), indent=0)
        os.replace(out + '.new', out)
