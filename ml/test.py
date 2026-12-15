from transformers import pipeline

fill = pipeline("fill-mask", model="models/model_trained_v2", tokenizer="models/model_trained_v2", top_k=5)

def print_text(text: str):
    for r in fill(text):
        print(f"\n{text} - \n {r['token_str']:<12} {r['score']:.4f}")


print_text("My bed is [MASK] under the floor")
print_text("please [MASK] me with task")
print_text("say [MASK] to your friends")

# I think results are really bad :(
# Maybe should i try give model some variants...
# Not actually in v2
# V2 version is just majestic...