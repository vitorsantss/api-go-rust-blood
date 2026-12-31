import sys


def lcg(x):
    return (x * 1103515245 + 12345) % 2147483648


def mandel(n):
    inside = 0
    for py in range(n):
        ci = 2.0 * py / n - 1.0
        for px in range(n):
            cr = 3.0 * px / n - 2.0
            zr = zi = 0.0
            i = 0
            while i < 100 and zr * zr + zi * zi <= 4.0:
                zr, zi = zr * zr - zi * zi + cr, 2.0 * zr * zi + ci
                i += 1
            if i == 100:
                inside += 1
    return inside


def sieve(n):
    composite = [False] * (n + 1)
    count = 0
    for i in range(2, n + 1):
        if not composite[i]:
            count += 1
            j = i * i
            while j <= n:
                composite[j] = True
                j += i
    return count


def hashmap(n):
    counts = {}
    x = 42
    for _ in range(n):
        x = lcg(x)
        k = x % 1000003
        counts[k] = counts.get(k, 0) + 1
    return len(counts) * 1000 + max(counts.values())


def sort(n):
    x = 42
    v = []
    for _ in range(n):
        x = lcg(x)
        v.append(x)
    v.sort()
    acc = 0
    for i in range(0, n, 1000):
        acc = (acc * 31 + v[i]) % 1000000007
    return acc


tasks = {"mandel": (mandel, 1000), "sieve": (sieve, 20000000), "map": (hashmap, 5000000), "sort": (sort, 3000000)}
if len(sys.argv) > 1:
    fn, size = tasks[sys.argv[1]]
    print(fn(size))
