public class Main {
    static final int N = 150;

    public static void main(String[] args) {
        long[][] a = new long[N][N];
        long[][] b = new long[N][N];

        for (int i = 0; i < N; i++) {
            for (int j = 0; j < N; j++) {
                a[i][j] = (long) (i * N + j + 1);
                b[i][j] = (long) (j * N + i + 1);
            }
        }

        long checksum = 0;
        for (int i = 0; i < N; i++) {
            for (int j = 0; j < N; j++) {
                long sum = 0;
                for (int k = 0; k < N; k++) {
                    sum += a[i][k] * b[k][j];
                }
                checksum += sum;
            }
        }

        System.out.println(checksum);
    }
}
