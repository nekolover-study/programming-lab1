#pragma once
#include <memory>
#include <stdexcept>
#include <utility>
#include <vector>

template <class T> class Array {
  std::unique_ptr<T[]> buf;
  size_t n = 0, cap = 0;

public:
  size_t size() const { return n; }
  T &at(size_t i) {
    if (i >= n)
      throw std::out_of_range("index");
    return buf[i];
  }
  void insert(size_t i, T v) {
    if (i > n)
      throw std::out_of_range("index");
    if (n == cap) {
      size_t c = cap ? cap * 2 : 4;
      auto next = std::make_unique<T[]>(c);
      for (size_t j = 0; j < n; ++j)
        next[j] = std::move(buf[j]);
      buf = std::move(next);
      cap = c;
    }
    for (size_t j = n; j > i; --j)
      buf[j] = std::move(buf[j - 1]);
    buf[i] = std::move(v);
    ++n;
  }
  void push(T x) { insert(n, std::move(x)); }
  T erase(size_t i) {
    T old = std::move(at(i));
    for (size_t j = i + 1; j < n; ++j)
      buf[j - 1] = std::move(buf[j]);
    buf[--n] = T{};
    return old;
  }
  std::vector<T> values() const {
    if (!n)
      return {};
    return {buf.get(), buf.get() + n};
  }
};
