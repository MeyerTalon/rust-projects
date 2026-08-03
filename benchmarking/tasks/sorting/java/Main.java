import java.util.Arrays;

public class Main {
    static final int N = 500_000;
    static final long MODULUS = 1_000_000_007L;

    public static void main(String[] args) {
        long state = 42;
        long[] arr = new long[N];
        for (int i = 0; i < N; i++) {
            state = (48271 * state) % 2147483647L;
            arr[i] = state % 1_000_000;
        }

        Arrays.sort(arr);

        long checksum = 0;
        for (int i = 0; i < N; i++) {
            long term = ((long) i + 1) * arr[i];
            checksum = (checksum + term) % MODULUS;
        }

        System.out.println(checksum);
    }
}
