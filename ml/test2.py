import torch
from transformers import AutoTokenizer, BertForMaskedLM

path = "models/model_trained_v2"


tokenizer = AutoTokenizer.from_pretrained(path)
model = BertForMaskedLM.from_pretrained(path)
model.eval()

def compare(text, candidates):
    inputs = tokenizer(text, return_tensors="pt")
    mask_index = (inputs["input_ids"][0] == tokenizer.mask_token_id).nonzero(
        as_tuple=True
    )[0].item()

    with torch.no_grad():
        outputs = model(**inputs)

    logits = outputs.logits[0, mask_index]
    probs = logits.softmax(dim=-1)

    ids = tokenizer.convert_tokens_to_ids(candidates)

    print(f"\n{text}")
    for word, i in sorted(zip(candidates, ids), key=lambda x: -logits[x[1]]):
        print(f"  {word:<10} logit={logits[i]:7.3f}  prob={probs[i]:.4f}")



compare("my bed is [MASK] under the floor.", ["still", "stand", "stuck"])
compare("please [MASK] me with this task.", ["help", "hello"])
compare("say [MASK] to your friend.", ["hello", "help"])
compare("they went to [MASK] house.", ["their", "there"])

"""
v1:
my bed is [MASK] under the floor.
  still      logit=  2.368  prob=0.0010
  stand      logit= -0.047  prob=0.0001
  stuck      logit= -1.766  prob=0.0000

please [MASK] me with this task.
  help       logit=  3.928  prob=0.0031
  hello      logit= -2.121  prob=0.0000

say [MASK] to your friend.
  help       logit=  4.993  prob=0.0107
  hello      logit= -2.075  prob=0.0000 # Um...

they went to [MASK] house.
  their      logit=  6.225  prob=0.0368
  there      logit=  2.149  prob=0.0006
"""


n = sum(p.numel() for p in model.parameters())
print(f"{n/1e6:.2f}M")