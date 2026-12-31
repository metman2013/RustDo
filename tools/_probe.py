import json, os, urllib.request, datetime as dt
T=os.environ["CLOUDFLARE_ANALYTICS_TOKEN"]; A=os.environ["CLOUDFLARE_ACCOUNT_ID"]
def q(query, v=None):
    r=urllib.request.Request("https://api.cloudflare.com/client/v4/graphql",data=json.dumps({"query":query,"variables":v or {}}).encode(),headers={"Authorization":"Bearer "+T,"Content-Type":"application/json"})
    return json.load(urllib.request.urlopen(r,timeout=60))
F="name type{name kind ofType{name kind ofType{name kind ofType{name}}}}"
def leaf(t):
    while t and not t.get("name"): t=t.get("ofType")
    return t and t["name"]
d=q('{__type(name:"account"){fields{%s}}}'%F)
fs=[f for f in ((d.get("data") or {}).get("__type") or {}).get("fields") or [] if "durable" in f["name"].lower()]
print(d.get("errors"), [f["name"] for f in fs])
for f in fs:
    if "torage" not in f["name"]: continue
    t=q('{__type(name:"%s"){fields{%s}}}'%(leaf(f["type"]),F))["data"]["__type"]
    for g in t["fields"]:
        sub=q('{__type(name:"%s"){fields{name}}}'%leaf(g["type"]))["data"]["__type"]
        print(f["name"],g["name"],[x["name"] for x in (sub or {}).get("fields") or []])
    s=str(dt.date.today()-dt.timedelta(days=6))
    for sel in ("max{storedBytes}","sum{storedBytes}"):
        x=q('query($a:String!,$s:Date!){viewer{accounts(filter:{accountTag:$a}){r:%s(limit:100,filter:{date_geq:$s}){%s dimensions{date}}}}}'%(f["name"],sel),{"a":A,"s":s})
        print(f["name"],sel,json.dumps((x.get("data") or {}).get("viewer",{}).get("accounts",[{}])[0].get("r") if x.get("data") else None),[e.get("message") for e in x.get("errors") or []])
