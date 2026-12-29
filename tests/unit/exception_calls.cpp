// ADDITIONAL_COMPILE_FLAGS: -std=c++20
#include <algorithm>
#include <iostream>
#include <stdlib.h>
#include <vector>

// Every kind of call propagates the exception of the function.
int check(int x) {
  if (x == 0) {
    throw 0;
  }
  return x;
}

struct Shape {
  virtual int area(int side) = 0;
};

struct Square : Shape {
  int area(int side) override { return check(side) * side; }
};

struct Number {
  int value;
  Number(int value) : value(value) {}
  Number(const Number &other) : value(other.value) {}
  Number operator/(const Number &other) const {
    return Number(value / check(other.value));
  }
  bool operator<(const Number &other) const {
    return value < check(other.value);
  }
  int operator()(int x) { return value + check(x); }
};

int &pick(int &x) {
  check(x);
  return x;
}

template <typename T> T twice(T x) { return check(x) * 2; }

int call(int (*fn)(int), int x) { return fn(x); }

int print(int x) {
  std::cout << "arg " << x << "\n";
  return x;
}

int add(int a, int b, int c) { return a + b + c; }

void run(int step, int x) {
  Square square;
  Shape *shape = &square;
  Number number(6);
  std::vector<int> numbers;
  int count = 0;
  auto lambda = [&count](int x) {
    ++count;
    return check(x);
  };
  try {
    switch (step) {
    case 0:
      std::cout << shape->area(x) << "\n";
      break;
    case 1:
      std::cout << (number / Number(x)).value << "\n";
      break;
    case 2:
      std::cout << (number < Number(x)) << number(x) << "\n";
      break;
    case 3:
      pick(x) = 7;
      std::cout << x << "\n";
      break;
    case 4:
      std::cout << twice(x) << call(check, x) << call(&twice<int>, x) << "\n";
      break;
    case 5:
      std::cout << lambda(1) << lambda(x) << "\n";
      break;
    case 6:
      // The arguments before the one that throws are evaluated.
      std::cout << add(print(1), check(x), print(3)) << "\n";
      break;
    case 7:
      if (check(1) && check(x)) {
        std::cout << "true\n";
      }
      break;
    case 8:
      numbers.push_back(check(1));
      numbers.push_back(check(x));
      break;
    }
  } catch (int) {
    std::cout << "caught " << count << numbers.size() << "\n";
  }
}

// Library functions call these.
bool greater(int a, int b) { return check(a) > check(b); }

struct Less {
  bool operator()(int a, int b) const { return check(a) < check(b); }
};

bool is_one(int x) { return check(x) == 1; }

int compare(const void *a, const void *b) {
  return check(*(const int *)a) - check(*(const int *)b);
}

int main() {
  for (int step = 0; step < 9; ++step) {
    run(step, 2);
    run(step, 0);
  }
  std::vector<int> v = {2, 3, 1};
  std::stable_sort(v.begin(), v.end(), greater);
  std::cout << v[0] << v[1] << v[2] << "\n";
  int a[] = {2, 3, 1};
  qsort(a, 3, sizeof(int), compare);
  std::cout << a[0] << a[1] << a[2] << "\n";
  void (*sort)(void *, size_t, size_t, int (*)(const void *, const void *)) =
      qsort;
  try {
    a[0] = 0; // compare throws
    sort(a, 3, sizeof(int), compare);
  } catch (int e) {
    std::cout << "sort " << e << "\n";
  }
  try {
    v[0] = 0; // greater throws
    std::stable_sort(v.begin(), v.end(), greater);
  } catch (int e) {
    std::cout << "stable_sort " << e << "\n";
  }
  try {
    std::stable_sort(v.begin(), v.end(), Less());
  } catch (int e) {
    std::cout << "stable_sort " << e << "\n";
  }
  std::vector<int> w = {1, 2, 1, 0, 1}; // is_one throws for the 0
  try {
    std::erase_if(w, is_one);
  } catch (int e) {
    std::cout << "erase_if " << e << w.size() << w[0] << "\n";
  }
  return 0;
}
