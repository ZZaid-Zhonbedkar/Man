#include <stdio.h>
#include <string.h>

long long answer;
const char * label;


int main(void) {
  answer = 42;
  label = "lexical scope demo";
  {
  long long answer = 10;
  answer = answer + 1;
  puts(label);
  printf("%lld\n", (long long)(answer));
  {
  long long answer = 99;
  printf("%lld\n", (long long)(answer));
  }
  printf("%lld\n", (long long)(answer));
  }
  printf("%lld\n", (long long)(answer));
  return 0;
}
