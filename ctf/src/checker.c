#include <stdio.h>
#include <string.h>

/*
 * Inner challenge: the flag is not stored in plaintext. Each byte is encoded
 * with a position-dependent XOR, so `strings` will not reveal it.
 */
static const unsigned char encoded_flag[] = {
    0x3c, 0x78, 0x58, 0xee, 0x3d, 0x42, 0x4d, 0x99, 0x01, 0x47, 0x2e, 0xbd,
    0x3a, 0x31, 0x66, 0x87, 0x59, 0x3b, 0x7d, 0x6b, 0xe5, 0xdf, 0xcb, 0x48,
    0x9c, 0xc1,
};

static const unsigned char key[] = {0x5a, 0x13, 0x37, 0x9c};

static int check(const char *candidate) {
    size_t len = strlen(candidate);
    if (len != sizeof(encoded_flag)) {
        return 0;
    }
    for (size_t i = 0; i < len; i++) {
        unsigned char decoded =
            encoded_flag[i] ^ key[i % sizeof(key)] ^ ((unsigned char)(i * 7));
        if ((unsigned char)candidate[i] != decoded) {
            return 0;
        }
    }
    return 1;
}

int main(void) {
    char candidate[128];
    printf("flag> ");
    fflush(stdout);
    if (fgets(candidate, sizeof(candidate), stdin) == NULL) {
        return 1;
    }
    candidate[strcspn(candidate, "\r\n")] = '\0';
    if (check(candidate)) {
        puts("correct");
        return 0;
    }
    puts("nope");
    return 1;
}
