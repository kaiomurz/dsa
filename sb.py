from pyrads import algos as al
from pyrads import ds

vec = [1,2,3,4,5,6]
print(al.binary_search(vec, 5))
print(al.binary_search(vec, 7))



bf = ds.BloomFilter(1000, .001)

bf.put("hello")
print(bf.might_contain("hello"))
print(bf.might_contain("goodbye"))