WIDTH = 300
HEIGHT = 300
MAX_ITER = 500


def main():
    checksum = 0

    for py in range(HEIGHT):
        for px in range(WIDTH):
            x0 = -2.0 + (px / (WIDTH - 1)) * 3.0
            y0 = -1.5 + (py / (HEIGHT - 1)) * 3.0

            x = 0.0
            y = 0.0
            it = 0

            while x * x + y * y <= 4.0 and it < MAX_ITER:
                xtemp = x * x - y * y + x0
                y = 2.0 * x * y + y0
                x = xtemp
                it += 1

            checksum += it

    print(checksum)


if __name__ == "__main__":
    main()
