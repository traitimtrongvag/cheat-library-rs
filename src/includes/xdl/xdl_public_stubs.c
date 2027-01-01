#include "xdl_iterate.h"
#include "xdl_lzma.h"

int xdl_iterate_get_full_pathname(uintptr_t base, char *buf, size_t buf_len) {
  (void)base;
  (void)buf;
  (void)buf_len;
  return -1;
}

int xdl_lzma_decompress(uint8_t *src, size_t src_size, uint8_t **dst, size_t *dst_size) {
  (void)src;
  (void)src_size;
  (void)dst;
  (void)dst_size;
  return -1;
}
