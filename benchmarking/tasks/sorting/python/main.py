N = 500_000
MODULUS = 1_000_000_007


def main():
    state = 42
    arr = [0] * N
    for i in range(N):
        state = (48271 * state) % 2147483647
        arr[i] = state % 1_000_000

    arr.sort()

    checksum = 0
    for i in range(N):
        term = (i + 1) * arr[i]
        checksum = (checksum + term) % MODULUS

    print(checksum)


if __name__ == "__main__":
    main()
