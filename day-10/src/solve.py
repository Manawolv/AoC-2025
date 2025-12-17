from sage.all import *

with open("input") as f:
    lines = f.readlines()

sum = 0
for line in lines:
    _, *buttons, joltages = line.split()
    buttons = [[int(n) for n in b[1:-1].split(",")] for b in buttons]
    joltages = [int(n) for n in joltages[1:-1].split(",")]

    p = MixedIntegerLinearProgram()
    x = p.new_variable(integer=True, nonnegative=True)

    for i, joltage in enumerate(joltages):
        row = [1 if i in b else 0 for b in buttons]
        p.add_constraint(p.sum(row[j] * x[j] for j in range(len(buttons))) == joltage)
    
    p.set_objective(p.sum(-x[j] for j in range(len(buttons))))
    sum += int(-p.solve() + 0.5)

print(sum)