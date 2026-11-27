#include <stdio.h>
#include <string.h>

int main(void) {
  long long x = 10;
  long long y = 9;
  x = x + y;
  printf("%lld\n", (long long)(x));
  return 0;
}
