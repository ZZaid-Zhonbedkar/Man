#include <stdio.h>
#include <string.h>

const char * greeting;

static void man_fn_say_hello(const char * greeting);
static void man_fn_say_hello(const char * greeting) {
  puts(greeting);
}

int main(void) {
  greeting = "Hello from a MAN function!";
  man_fn_say_hello(greeting);
  return 0;
}
