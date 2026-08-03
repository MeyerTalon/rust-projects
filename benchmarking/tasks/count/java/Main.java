public class Main {
    public static void main(String[] args) {
        long n = 100_000_000L;
        long sum = 0;
        for (long i = 1; i <= n; i++) {
            sum += i;
        }
        System.out.println(sum);
    }
}
