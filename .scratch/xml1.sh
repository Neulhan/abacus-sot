cd /work/.scratch
/work/build/abacus -f sel.dat xml > /tmp/x1.txt 2>&1
/work/build/abacus -f sel.dat xml > /tmp/x2.txt 2>&1
cmp /tmp/x1.txt /tmp/x2.txt && echo STABLE
grep -c "" /tmp/x1.txt
grep 'account id' /tmp/x1.txt | head -12
/work/build/abacus -f sel.dat xml 'Food' | grep -v "^ *<\(/\|quantity\|symbol\|commodity\|amount\)" | head -60
