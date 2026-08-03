N = 150


def main():
    a = [[i * N + j + 1 for j in range(N)] for i in range(N)]
    b = [[j * N + i + 1 for j in range(N)] for i in range(N)]

    checksum = 0
    for i in range(N):
        for j in range(N):
            s = 0
            for k in range(N):
                s += a[i][k] * b[k][j]
            checksum += s

    print(checksum)


if __name__ == "__main__":
    main()
