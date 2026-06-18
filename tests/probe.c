#include <stdio.h>
#include <stdlib.h>

int main(int argc, char **argv) {
    printf("argc=%d\n", argc);
    for (int i = 0; i < argc; i++) {
        printf("argv[%d]=%s\n", i, argv[i]);
    }
    const char *value = getenv("RPACK_TEST_ENV");
    printf("env=%s\n", value ? value : "<none>");
    return 7;
}
