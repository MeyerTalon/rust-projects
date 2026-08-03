public class Main {
    public static void main(String[] args) {
        int limit = 10_000_000;
        boolean[] isComposite = new boolean[limit + 1];
        long count = 0;

        for (int i = 2; i <= limit; i++) {
            if (!isComposite[i]) {
                count++;
                for (long j = (long) i * i; j <= limit; j += i) {
                    isComposite[(int) j] = true;
                }
            }
        }

        System.out.println(count);
    }
}
