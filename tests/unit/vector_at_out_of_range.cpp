#include <stdio.h>
#include <vector>

int get(const std::vector<int> &v, size_t i) { return v.at(i); }

int main() {
  std::vector<int> v = {1, 2, 3};
  std::vector<int> *p = &v;
  v.at(0) += 5;
  int *second = &p->at(1);
  *second = get(v, 0);
  printf("%d %d %d\n", v.at(0), get(v, 1), p->at(2));
  try {
    p->at(3) = 1;
  } catch (...) {
    printf("out of range\n");
  }
  try {
    printf("%d\n", get(v, 4));
  } catch (...) {
    printf("out of range\n");
  }
  return 0;
}
