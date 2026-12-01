import os
from collections import Counter
from functools import reduce

file_path = os.path.dirname(__file__)+'/input.txt'

with open(file_path) as file:
    nums = file.read().split()

freqs = Counter(nums)
part_1 = reduce(lambda x,y: x * int(y[0]), freqs.most_common(3),1)
print(part_1)

for value in freqs:
    freqs[value] *= -1
part_2 = reduce(lambda x,y: x * int(y[0]), freqs.most_common(3),1) 
print(part_2)