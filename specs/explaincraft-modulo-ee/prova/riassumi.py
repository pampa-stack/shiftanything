import json,sys
t=open(sys.argv[1]).read()
dec=json.JSONDecoder();i=0
while i<len(t):
    while i<len(t) and t[i].isspace(): i+=1
    if i>=len(t): break
    o,j=dec.raw_decode(t,i); i=j
    print("==",o['question'],round(o['seconds']),"s att",o['attempts'],"none",o['none'],"kept",len(o['kept']))
    for k in o['kept']:
        c=k['cites'][0]; print("  KEEP en:",k['text']['en'][:130]); print("       it:",k['text']['it'][:100]); print("       ",c['path'],c['lines'],"|",c['quote'][:100])
    from collections import Counter
    print("  DROP:",dict(Counter(d['reason'][:40] for d in o['discarded'])))
