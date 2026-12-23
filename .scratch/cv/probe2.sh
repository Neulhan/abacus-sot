cd /work/.scratch/cv
A=${A:-/work/build/abacus}
r() { echo "=== $*"; $A "$@" 2>&1 | head -${N:-30}; }
for f in d2 d3 d4; do r -f j.dat convert $f.csv; done
printf 'date,payee,amount,total\n2011/12/13,P,5.00,100.00\n2011/12/14,Q,6.00,106.00\n' > tot.csv
r -f j.dat convert tot.csv
printf 'date,payee,amount\n2011/12/13,P,5.00\n2011/12/14,Q,oops\n2011/12/15,R,7\n' > e1.csv
r -f j.dat convert e1.csv
printf 'date,payee,amount\n2011/12/13,P,5.00\n\n2011/12/15,R,7\n' > e2.csv
r -f j.dat convert e2.csv
printf '# comment\ndate,payee,amount\n# another\n2011/12/13,P,5.00\n2011/12/15,R,7\n' > c1.csv
r -f j.dat convert c1.csv
printf 'date\tpayee\tamount\n2011/12/13\tP Q\t5.00\n' > tab.csv
r -f j.dat convert tab.csv --csv-separator tab
r -f j.dat convert tab.csv --csv-separator '\t'
printf 'date;payee;amount\n2011/12/13;P Q;5.00\n' > semi.csv
r -f j.dat convert semi.csv --csv-separator ';'
printf 'date,payee,debit,credit\n2011/12/13,P,5.00,\n2011/12/14,Q,,6.00\n2011/12/15,R,5,6\n' > dc.csv
r -f j.dat convert dc.csv
printf 'date,payee,debit,credit\n2011/12/13,P,5.00,\n2011/12/14,Q,,6.00\n' > dc2.csv
r -f j.dat convert dc2.csv --invert
printf 'date,payee,amount\n' > hdr.csv
r -f j.dat convert hdr.csv
: > empty.csv
r -f j.dat convert empty.csv
printf 'foo,bar\n1,2\n' > nodate.csv
r -f j.dat convert nodate.csv
printf 'posted,date,description,amount,Check\n2011/12/20,2011/12/13,"A ""quoted"", name",5.00,12\n' > q.csv
r -f j.dat convert q.csv
printf 'date,payee,amount\n2011/12/13,"unterminated,5.00\n' > q2.csv
r -f j.dat convert q2.csv
printf 'date,payee,amount\n2011/12/13,Old,5.00\n2011/12/14,Oldie Store,7.00\n2011/12/15,Zzz,1\n' > am.csv
r -f j.dat convert am.csv --auto-match
r -f j.dat convert am.csv --account Assets:Cash
r -f j.dat convert am.csv --account Assets:Cash --rich-data --now=2020/02/02
r -f j.dat convert am.csv --rich-data --now=2020/02/02
r -f j.dat convert am.csv -V
r -f j.dat convert am.csv --columns=60
r -f j.dat convert am.csv --raw
r -f j.dat convert am.csv desc Old
