from datasets import load_dataset
from transformers import (
    BertConfig,
    BertForMaskedLM,
    PreTrainedTokenizerFast,
    DataCollatorForLanguageModeling, TrainingArguments,
    Trainer,
)

tokenizer = PreTrainedTokenizerFast(
    tokenizer_file="tokenizer.json",
    unk_token="[UNK]",
    pad_token="[PAD]",
    cls_token="[CLS]",
    sep_token="[SEP]",
    mask_token="[MASK]",
    model_max_length=128,
)

config = BertConfig(
    hidden_size=384,
    num_hidden_layers=6,
    num_attention_heads=6,
    intermediate_size=1536,
    max_position_embeddings=128,
    vocab_size=len(tokenizer),
    pad_token_id=tokenizer.pad_token_id,
)

model = BertForMaskedLM(config)
dataset = load_dataset(
    "text",
    data_files={"train": "data/train.txt", "val": "data/val.txt"},
)


def tokenize(batch):
    return tokenizer(
        batch["text"],
        truncation=True,
        max_length=128,
        return_special_tokens_mask=True,
    )


tokenized = dataset.map(
    tokenize,
    batched=True,
    remove_columns=["text"],
    num_proc=4,
)

collator = DataCollatorForLanguageModeling(
    tokenizer,
    mlm=True,
    mlm_probability=0.15,
)

arguments = TrainingArguments(
    output_dir="checkpoints_v2/",
    eval_strategy="epoch",
    save_strategy="epoch",
    save_total_limit=1,
    learning_rate=3e-4,
    weight_decay=0.1,
    num_train_epochs=10,
    per_device_eval_batch_size=128,
    per_device_train_batch_size=128,
    bf16=True,
    logging_steps=500,
)

trainer = Trainer(
    model=model,
    args=arguments,
    train_dataset=tokenized['train'],
    eval_dataset=tokenized['val'],
    data_collator=collator,
    processing_class=tokenizer
)

trainer.train()
trainer.save_model("models/model_trained_v2")
tokenizer.save_pretrained("models/model_trained_v2")


# 2 h 20 m training..