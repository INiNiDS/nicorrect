from tokenizers import Tokenizer, models, normalizers, pre_tokenizers, trainers, processors

tokenizer = Tokenizer(models.WordPiece(unk_token="[UNK]"))
tokenizer.normalizer = normalizers.BertNormalizer(lowercase=True)
tokenizer.pre_tokenizer = pre_tokenizers.BertPreTokenizer()

trainer = trainers.WordPieceTrainer(
    vocab_size=30_000,
    special_tokens=["[PAD]", "[UNK]", "[CLS]", "[SEP]", "[MASK]"],
    min_frequency=2
)

tokenizer.post_processor = processors.TemplateProcessing(
    single="[CLS] $A [SEP]",
    special_tokens=[
        ("[CLS]", 2),
        ("[SEP]", 3),
    ]
)

tokenizer.train(["data/train.txt"], trainer)
tokenizer.save("tokenizer.json")

output = tokenizer.encode("My bed is [MASK] under the floor.")
print("Tokens:", output.tokens)
print("IDs", output.ids)