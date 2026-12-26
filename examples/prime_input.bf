initialize base values for characters (cell 0: 10 newline / cell 1: 32 space / cell 2: 80 char P)
++++++++++[>+>+++>++++++++<<<-]>>++>

output "Prime" and space
.++++++++++++++++++++++++++++++++++.---------.++++.--------.<.>

output "Number" and space
-----------------------.+++++++++++++++++++++++++++++++++++++++.--------.-----------.+++.+++++++++++++.<.>

output "Generator" and newline
-------------------------------------------.++++++++++++++++++++++++++++++.+++++++++.---------.+++++++++++++.-----------------.+++++++++++++++++++.-----.+++.<<.>>

output divider line (22 hyphens) and newline
[-]+++++++++++++++++++++++++++++++++++++++++++++......................<<.>>

output "Enter N" and space
++++++++++++++++++++++++.+++++++++++++++++++++++++++++++++++++++++.++++++.---------------.+++++++++++++.<.>------------------------------------.<.>

output range and colon space
--------------------------------------.++++++++++.-----.+++++.+++..------------.+++++++++++++++++.<.>

reset used cells to 0
[-]<[-]<[-]<

read characters until newline or EOF then multiply by 10 and add
>>+[[-]<,[----------[---[-----------------------------------<[>>>++++++++++<<<-]>>>[<<<+>>>-]<<[<+>-]>+<]]]>]<<

output blank line after input
>++++++++++.[-]<

set cell 0 to remaining count (N minus 1) and cell 1 to current candidate (starts at 2)
->++<

loop while remaining count is not 0
[
  set cell 2 (prime flag) to 1 and copy candidate to cell 3 (divisor)
  >>+<[>>+>+<<<-]>>>[<<<+>>>-]<

  trial division loop starting from candidate minus 2
  --[
    copy dividend (candidate) and divisor to working cells
    <<[>>>+>+<<<<-]>>>>[<<<<+>>>>-]<<[>>+>+<<<-]>>>[<<<+>>>-]<

    compute remainder using division algorithm
    +<[->-[>+>>]>[+[-<+>]>+>>]<<<<<]>[-]>>

    if remainder is 0 (divisible) set cell 2 prime flag to 0
    [-]+<[>-<[-]]>[-<<<<<[-]>>>>>]<<<<

    decrement divisor for next trial division
    -
  ]<

  if prime flag is still 1 output candidate in decimal
  [
    clear flag then copy candidate and divide by 10 (extract ones digit)
    [-]<[>>>+>+<<<<-]>>>>[<<<<+>>>>-]++++++++++<[->-[>+>>]>[+[-<+>]>+>>]<<<<<]>[-]>[>>>>+<<<<-]>[<<<+>>>-]<<

    divide quotient by 10 again (extract hundreds and tens digits)
    ++++++++++<[->-[>+>>]>[+[-<+>]>+>>]<<<<<]>[-]>>

    if hundreds digit is not 0 output it and set flag for tens digit
    [>+<++++++++++++++++++++++++++++++++++++++++++++++++.[-]]>

    output tens digit if hundreds digit was output or tens digit is not 0
    [-<<++++++++++++++++++++++++++++++++++++++++++++++++.[-]>>]<<[++++++++++++++++++++++++++++++++++++++++++++++++.[-]]>>>>

    output ones digit and newline
    ++++++++++++++++++++++++++++++++++++++++++++++++.[-]++++++++++.[-]<<<<<<<<
  ]

  increment candidate and decrement remaining count
  <+<-
]

