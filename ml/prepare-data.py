import os
import datasets

os.makedirs("./data", exist_ok=True)
dataset1 = datasets.load_dataset(
    "HuggingFaceFW/fineweb-edu",
    "sample-10BT",
    split="train",
    streaming=True,
)

with open("data/train.txt", "w", encoding="utf-8") as train:
    with open("data/val.txt", "w", encoding="utf-8") as val:
        train_count = 0
        val_count = 0
        for row in dataset1:
            if val_count >= 40_000:
                break
            texts = row["text"].split("\n")
            for text in texts:
                strip = text.strip()
                if len(strip) >= 40:
                    if train_count <= 800_000:
                        train_count += 1
                        train.write(strip + "\n")
                    else:
                        val_count += 1
                        val.write(strip + "\n")
                        if val_count >= 40_000:
                            break

dataset2_train = datasets.load_dataset(
    "roneneldan/TinyStories",
    split="train",
    streaming=True,
)

with open("data/train.txt", "a", encoding="utf-8") as train:
    train_count = 0
    for row in dataset2_train:
        if train_count > 200_000:
            break
        texts = row["text"].split("\n")
        for text in texts:
            strip = text.strip()
            if len(strip) >= 40:
                if train_count <= 200_000:
                    train_count += 1
                    train.write(strip + "\n")
                else:
                    break


dataset2_validation = datasets.load_dataset(
    "roneneldan/TinyStories",
    split="validation",
    streaming=True,
)

with open("data/val.txt", "a", encoding="utf-8") as val:
    val_count = 0
    for row in dataset2_validation:
        if val_count > 10_000:
            break
        texts = row["text"].split("\n")
        for text in texts:
            strip = text.strip()
            if len(strip) >= 40:
                if val_count <= 10_000:
                    val_count += 1
                    val.write(strip + "\n")
                else:
                    break
