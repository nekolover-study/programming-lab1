#pragma once
#include "list.hpp"

template <class T, bool Lifo> class Buffer {
  List<T, false> data;

public:
  void push(T x) { data.insert(Lifo ? 0 : data.size(), std::move(x)); }
  T pop() { return data.erase(0); }
  T &front() { return data.at(0); }
  size_t size() const { return data.size(); }
  std::vector<T> values() const { return data.values(); }
};
template <class T> using Stack = Buffer<T, true>;
template <class T> using Queue = Buffer<T, false>;
