#include <stdio.h>
#include <string.h>

long long x;
long long y;


int main(void) {
  x = 10;
  y = 8;
  printf("%lld\n", (long long)(x + y));
  printf("%lld\n", (long long)(x - y));
  printf("%lld\n", (long long)(x * y));
  printf("%g\n", ((double)(x) / (double)(y)));
  printf("%lld\n", (long long)(x % y));
  puts("Please note that nested operations as above are possible in Man");
  return 0;
}
