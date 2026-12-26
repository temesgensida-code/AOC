with open('input.txt', 'r', encoding='utf-8') as f:
    data = f.read().strip().splitlines()

class Solution:
    def __init__(self, data):
        self.data = data
        self.collect = dict()

    def count_items(self):
        for item in self.data:
            if item in self.collect:
                self.collect[item] += 1
            else:
                self.collect[item] = 1
        return self.collect

    def solution(self):
        frequent_three = sorted(self.collect.items(), key=lambda x: x[1], reverse=True)[:3]
        return frequent_three

    def multipler(self, frequent_three):
        result = 1
        for item in frequent_three:
            result *= int(item[0])
        return result

if __name__ == "__main__":
    sol = Solution(data)
    sol.count_items()
    frequent_three = sol.solution()
    result = sol.multipler(frequent_three)
    print(result)