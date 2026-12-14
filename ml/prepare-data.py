import os
import datasets

os.makedirs("./data")
dataset = datasets.load_dataset(
    "HuggingFaceFW/fineweb-edu",
    "sample-10BT",
    split="train",
    streaming=True
)

with open("data/train.txt", "w", encoding="utf-8") as train:
    with open("data/val.txt", "w", encoding="utf-8") as val:
        train_count = 0
        val_count = 0
        for row in dataset:
            if val_count >= 5_000:
                break
            texts = row["text"].split("\n")
            for text in texts:
                strip = text.strip()
                if len(strip) >= 40:
                    if train_count <= 100_000:
                        train_count += 1
                        train.write(strip + "\n")
                    else:
                        val_count += 1
                        val.write(strip + "\n")
                        if val_count >= 5_000:
                            break
