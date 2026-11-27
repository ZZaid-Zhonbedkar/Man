#include <stdio.h>
#include <string.h>

long long x;

static void man_fn_multiply(long long x);
static void man_fn_multiply(long long x) {
  long long y = 3;
  printf("%lld\n", (long long)(x * y));
}

int main(void) {
  x = 33;
  man_fn_multiply(x);
  return 0;
}
