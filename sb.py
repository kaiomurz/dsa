from pyrads import ds

bf = ds.BloomFilter(capacity=1000, fp_prob=.0001)
bf.put("hello")
print(bf.might_contain("hello"))
print(bf.might_contain("goodbye"))
bf.put(1)
print(bf.might_contain(1))
print(bf.might_contain(2))
