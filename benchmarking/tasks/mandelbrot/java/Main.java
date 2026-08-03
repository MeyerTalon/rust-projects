public class Main {
    static final int WIDTH = 300;
    static final int HEIGHT = 300;
    static final long MAX_ITER = 500;

    public static void main(String[] args) {
        long checksum = 0;

        for (int py = 0; py < HEIGHT; py++) {
            for (int px = 0; px < WIDTH; px++) {
                double x0 = -2.0 + ((double) px / (WIDTH - 1)) * 3.0;
                double y0 = -1.5 + ((double) py / (HEIGHT - 1)) * 3.0;

                double x = 0.0, y = 0.0;
                long iter = 0;

                while (x * x + y * y <= 4.0 && iter < MAX_ITER) {
                    double xtemp = x * x - y * y + x0;
                    y = 2.0 * x * y + y0;
                    x = xtemp;
                    iter++;
                }

                checksum += iter;
            }
        }

        System.out.println(checksum);
    }
}
