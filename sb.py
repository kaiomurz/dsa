from pyrads import ds
from dataclasses import dataclass

bf = ds.BloomFilter(capacity=1000, fp_prob=.0001)
bf.put("hello")
print(bf.might_contain("hello"))
print(bf.might_contain("goodbye"))
bf.put(1)
print(bf.might_contain(1))
print(bf.might_contain(2))

@dataclass
class Person:
    name: str
    age: int

alice = Person('Alice', 30)
bob = Person('Bob', 40)

bf.put(alice)
print(bf.might_contain(alice))
print(bf.might_contain(bob))

try:
    bf_bad = ds.BloomFilter(capacity=0, fp_prob=-0.1)
except Exception as e:
    print(e)

print("done")