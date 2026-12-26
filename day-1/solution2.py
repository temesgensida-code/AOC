with open('input.txt','r',encoding='utf-8') as f:
    data=f.read().strip().splitlines()

class Solution2:
    def __init__(self,data):
        self.data=data
        self.collect=dict()

    def counter(self):
        for item in self.data:
            if item in self.collect:
                self.collect[item]+=1
            else:
                self.collect[item]=1
        return self.collect
    
    def less_frequent_three(self):
        less_freq_three=sorted(self.collect.items(), key=lambda item: item[1])[:3]
        return less_freq_three
    def result(self, less_freq_three):
        result=1
        for items in less_freq_three:
            result*=int(items[0])
        return result
if __name__=="__main__":
    sol=Solution2(data)
    sol.counter()
    less_freq_three=sol.less_frequent_three()
    print(less_freq_three)
    print(sol.result(less_freq_three))