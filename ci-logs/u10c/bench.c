#include <openssl/bn.h>
#include <stdio.h>
#include <time.h>
int main(void){
  BN_CTX*c=BN_CTX_new(); BIGNUM*p=NULL,*g=BN_new(),*x=BN_new(),*r=BN_new();
  BN_hex2bn(&p,"FFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74020BBEA63B139B22514A08798E3404DDEF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245E485B576625E7EC6F44C42E9A63A36210000000000090563");
  BN_set_word(g,2); BN_hex2bn(&x,"A3F1B2C4D5E6F708192A3B4C5D6E7F8091A2B3C4");
  struct timespec a,b; int n=2000; clock_gettime(CLOCK_MONOTONIC,&a);
  for(int i=0;i<n;i++){ BN_add_word(x,1); BN_mod_exp(r,g,x,p,c);} clock_gettime(CLOCK_MONOTONIC,&b);
  printf("OpenSSL BN_mod_exp 768/160: %.4f ms each\n",((b.tv_sec-a.tv_sec)*1e3+(b.tv_nsec-a.tv_nsec)/1e6)/n); return 0;}
