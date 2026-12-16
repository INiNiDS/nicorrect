from safetensors.torch import load_file, save_file

path = "models/model_trained_v2/model.safetensors"
tensors = load_file(path)

if "cls.predictions.decoder.weight" not in tensors:
    tensors["cls.predictions.decoder.weight"] = tensors["bert.embeddings.word_embeddings.weight"].clone()

if "cls.predictions.decoder.bias" not in tensors and "cls.predictions.bias" in tensors:
    tensors["cls.predictions.decoder.bias"] = tensors["cls.predictions.bias"].clone()

save_file(tensors, path)
print("Done! Weights cloned and saved.")