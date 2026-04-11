mod dto;

use gloo_net::http::Request;
use serde_wasm_bindgen::to_value;
use wasm_bindgen::prelude::*;
use web_sys::Storage;

use crate::dto::{
    CreatePostRequest, CreatePostResponse, LoginRequest, LoginResponse, Post, RegisterRequest,
    RegisterResponse, UpdatePostRequest, UpdatePostResponse,
};

const STORAGE: &str = "blog_token";
const USER_ID: &str = "user_id";

fn js_err<E: ToString>(e: E) -> JsValue {
    JsValue::from_str(&e.to_string())
}

#[wasm_bindgen]
pub struct BlogApp {
    base_url: String,
    token: Option<String>,
    user_id: Option<i64>,
}

#[wasm_bindgen]
impl BlogApp {
    #[wasm_bindgen(constructor)]
    pub fn new(url: &str) -> Self {
        let token = Self::get_token_from_storage();
        let user_id = Self::get_user_id_from_storage();
        Self {
            base_url: url.into(),
            token,
            user_id,
        }
    }

    #[wasm_bindgen]
    pub fn is_logged_in(&self) -> bool {
        self.token.is_some()
    }

    #[wasm_bindgen]
    pub fn logout(&mut self) {
        self.token = None;
        Self::clear_storage();
    }

    #[wasm_bindgen]
    pub fn is_author(&self, author_id: i64) -> bool {
        match self.user_id {
            Some(id) => id == author_id,
            None => false,
        }
    }

    #[wasm_bindgen]
    pub async fn load_posts(&self) -> Result<JsValue, JsValue> {
        let url = format!("{}/api/public/posts", self.base_url.trim_end_matches('/'));

        let resp = Request::get(&url)
            .send()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        let posts: Vec<Post> = resp
            .json()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        let js_value = to_value(&posts).map_err(|e| JsValue::from_str(&e.to_string()))?;

        Ok(js_value)
    }

    #[wasm_bindgen]
    pub async fn register(
        &mut self,
        username: String,
        email: String,
        password: String,
    ) -> Result<JsValue, JsValue> {
        let url = format!(
            "{}/api/public/register",
            self.base_url.trim_end_matches('/')
        );
        let body = serde_json::to_string(&RegisterRequest {
            username,
            email,
            password,
        })
        .map_err(|e| JsValue::from_str(&e.to_string()))?;

        let response = Request::post(&url)
            .header("Content-Type", "application/json")
            .body(body)
            .map_err(js_err)?
            .send()
            .await
            .map_err(js_err)?;

        let data: RegisterResponse = response
            .json()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        let js_value = to_value(&data).map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(js_value)
    }

    #[wasm_bindgen]
    pub async fn login(&mut self, username: String, password: String) -> Result<JsValue, JsValue> {
        let url = format!("{}/api/public/login", self.base_url.trim_end_matches('/'));
        let body = serde_json::to_string(&LoginRequest { username, password })
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        let resp = Request::post(&url)
            .header("Content-Type", "application/json")
            .body(body)
            .map_err(js_err)?
            .send()
            .await
            .map_err(js_err)?;

        let data: LoginResponse = resp
            .json()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        let js_value = to_value(&data).map_err(|e| JsValue::from_str(&e.to_string()))?;

        self.token = Some(data.token.clone());
        self.user_id = Some(data.user_id);
        Self::save_token_to_storage(&data.token);
        Self::save_user_id_to_storage(data.user_id);

        Ok(js_value)
    }

    #[wasm_bindgen]
    pub async fn create_post(
        &mut self,
        title: String,
        content: String,
    ) -> Result<JsValue, JsValue> {
        let url = format!(
            "{}/api/protected/posts",
            self.base_url.trim_end_matches('/')
        );
        let body = serde_json::to_string(&CreatePostRequest { title, content })
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        let mut request = Request::post(&url).header("Content-Type", "application/json");

        if let Some(token) = &self.token {
            request = request.header("Authorization", &format!("Bearer {}", token));
        }

        let response = request
            .body(body)
            .map_err(js_err)?
            .send()
            .await
            .map_err(js_err)?;

        let data: CreatePostResponse = response
            .json()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        let js_value = to_value(&data).map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(js_value)
    }

    #[wasm_bindgen]
    pub async fn delete_post(&mut self, id: i64) -> Result<(), JsValue> {
        let url = format!(
            "{}/api/protected/posts/{}",
            self.base_url.trim_end_matches('/'),
            id
        );

        let mut request = Request::delete(&url).header("Content-Type", "application/json");

        if let Some(token) = &self.token {
            request = request.header("Authorization", &format!("Bearer {}", token));
        }

        let _ = request.send().await.map_err(js_err)?;

        Ok(())
    }

    #[wasm_bindgen]
    pub async fn update_post(
        &mut self,
        id: i64,
        title: String,
        content: String,
    ) -> Result<JsValue, JsValue> {
        let url = format!(
            "{}/api/protected/posts/{}",
            self.base_url.trim_end_matches('/'),
            id
        );
        let body = serde_json::to_string(&UpdatePostRequest { id, title, content })
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        let mut request = Request::put(&url).header("Content-Type", "application/json");

        if let Some(token) = &self.token {
            request = request.header("Authorization", &format!("Bearer {}", token));
        }

        let response = request
            .body(body)
            .map_err(js_err)?
            .send()
            .await
            .map_err(js_err)?;

        let data: UpdatePostResponse = response
            .json()
            .await
            .map_err(|e| JsValue::from_str(&e.to_string()))?;

        let js_value = to_value(&data).map_err(|e| JsValue::from_str(&e.to_string()))?;
        Ok(js_value)
    }
}

impl BlogApp {
    fn storage() -> Option<Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    fn save_token_to_storage(token: &str) {
        if let Some(storage) = Self::storage() {
            let _ = storage.set(STORAGE, token);
        }
    }

    fn get_token_from_storage() -> Option<String> {
        Self::storage()?.get(STORAGE).ok()?
    }

    fn save_user_id_to_storage(user_id: i64) {
        if let Some(storage) = Self::storage() {
            let _ = storage.set(USER_ID, &user_id.to_string());
        }
    }

    fn get_user_id_from_storage() -> Option<i64> {
        let s = Self::storage()?.get(USER_ID).ok()?;
        match s {
            Some(s) => Some(s.parse::<i64>().ok()?),
            None => None,
        }
    }

    fn clear_storage() {
        if let Some(storage) = Self::storage() {
            let _ = storage.delete(STORAGE);
            let _ = storage.delete(USER_ID);
        }
    }
}
