#include <stdio.h>
#include <string.h>

int main(void) {
  const char * yesorno = "";
  printf("%s", "Yes or NO? :"); char man_input_yesorno[4096]; if (!fgets(man_input_yesorno, sizeof man_input_yesorno, stdin)) man_input_yesorno[0] = 0; man_input_yesorno[strcspn(man_input_yesorno, "\n")] = 0; yesorno = man_input_yesorno;
  puts(yesorno);
  return 0;
}
