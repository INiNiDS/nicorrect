use candle_core::{DType, Device, IndexOp, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::bert::BertForMaskedLM;
use candle_transformers::models::bert::Config;
use color_eyre::eyre::eyre;
use std::env;
use std::fs::read_to_string;
use std::path::PathBuf;
use tokenizers::{EncodeOptions, Tokenizer};

pub struct Nn {
    model: BertForMaskedLM,
    tokenizer: Tokenizer
}

impl Nn {
    pub fn new() -> color_eyre::Result<Self> {
        let path = PathBuf::from(env::var("MODEL_PATH").unwrap_or("../ml/models/model_trained_v2".to_string()));
        let vb = unsafe { VarBuilder::from_mmaped_safetensors(&[path.join("model.safetensors")], DType::F32, &Device::Cpu)? };// Bfff unsafe!
        let config: Config = serde_json::from_str(&read_to_string(path.join("config.json"))?)?;
        let model = BertForMaskedLM::load(vb, &config)?;
        let tokenizer = tokenizers::from_file(path.join("tokenizer.json")).map_err(|e| eyre!(e))?;
        Ok(Self {
            model,
            tokenizer,
        })
    }

    pub fn pick_best(&self, text_with_mask: &str, candidates: &Vec<&String>) -> color_eyre::Result<String> {
        let encoding = self.tokenizer.encode(text_with_mask, &EncodeOptions::default()).wait().map_err(|err| eyre!(err))?;
        let token_ids = encoding[0].ids();
        let pos = match token_ids.iter().position(|&id| id == 4) {
            Some(pos) => {pos} // Mask token in ml
            None => {0}
        };
        let input_ids = Tensor::new(token_ids, &Device::Cpu)?.unsqueeze(0)?;
        let token_type_id = input_ids.zeros_like()?;
        let attention_mask = input_ids.ones_like()?;
        let logits = self.model.forward(&input_ids, &token_type_id, Some(&attention_mask))?;
        let logits_for_mask = logits.i((0, pos))?;
        let mask_logits = logits_for_mask.to_vec1::<f32>()?;
        let mut best_score = f32::NEG_INFINITY;
        let mut best_candidate = "";
        for candidate in candidates {
            let Some(id) = self.tokenizer.token_to_id(candidate) else {continue};
            let score = mask_logits[id as usize];
            if score > best_score {
                best_score = score;
                best_candidate = candidate
            }
        }

        Ok(best_candidate.to_string())
    }
}
