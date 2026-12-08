/*
 * Reconstructed from the dumped checker's .text. This is not the original
 * source; it is the simplest C shape that matches the compare loop.
 */
#include <string.h>

static const unsigned char enc[26] = {
    0x3c, 0x78, 0x58, 0xee, 0x3d, 0x42, 0x4d, 0x99, 0x01, 0x47, 0x2e, 0xbd,
    0x3a, 0x31, 0x66, 0x87, 0x59, 0x3b, 0x7d, 0x6b, 0xe5, 0xdf, 0xcb, 0x48,
    0x9c, 0xc1,
};
static const unsigned char key[4] = {0x5a, 0x13, 0x37, 0x9c};

int check(const char *candidate) {
    if (strlen(candidate) != sizeof(enc)) {
        return 0;
    }
    for (size_t i = 0; i < sizeof(enc); i++) {
        unsigned char decoded = enc[i] ^ key[i % 4] ^ (unsigned char)(i * 7);
        if ((unsigned char)candidate[i] != decoded) {
            return 0;
        }
    }
    return 1;
}
