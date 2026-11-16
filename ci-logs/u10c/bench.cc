// upstream peer-mse.cc DH::publicKey/setPeerPublicKey arithmetic with the upstream wide-integer header
#include <math/wide_integer/uintwide_t.h>
#include <array>
#include <chrono>
#include <cstdio>
using wkey_t = math::wide_integer::uintwide_t<768, uint64_t>;
using pk_t = math::wide_integer::uintwide_t<160>;
int main() {
  auto const P = wkey_t{"0xFFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74020BBEA63B139B22514A08798E3404DDEF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245E485B576625E7EC6F44C42E9A63A36210000000000090563"};
  auto const G = wkey_t{2U};
  pk_t x{"0xA3F1B2C4D5E6F708192A3B4C5D6E7F8091A2B3C4"};
  int n = 300;
  wkey_t acc{};
  auto t = std::chrono::steady_clock::now();
  for (int i = 0; i < n; i++) { x += 1; acc = math::wide_integer::powm(G, x, P); }
  auto e = std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - t).count();
  std::printf("upstream wide_integer powm 768/160: %.4f ms each (n=%d) %d\n", e / n, n, static_cast<int>(static_cast<uint8_t>(acc & 0xFF)));
}
