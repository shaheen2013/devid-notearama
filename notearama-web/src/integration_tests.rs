#[cfg(test)]
mod tests {
    use actix_web::cookie::Cookie;
    use actix_web::web::Json;
    use actix_web::{
      App,
      http::header::ContentType,
      middleware::from_fn,
      web,
    };

    // use super::*;

    use crate::error::NotearamaWebError;
    use crate::middleware::cookies::cookies;
    use crate::handlers::forms::signup_form;
    use crate::handlers::submissions::signup_submit;
    //use crate::handlers::submissions::test_user_delete;
    use crate::state::AppState;
    use crate::utilities::session::SignupBody;

    use actix_web::test;

    use actix_web::http::{header::USER_AGENT, header::X_FORWARDED_FOR};
    
    #[derive(Debug)]
    struct SessionCookies<'a> {
      pub sid: Cookie<'a>,
      pub csrf: String,
    }


    #[actix_web::test]
    async fn test_signup() -> Result<(), NotearamaWebError> {
      pub fn test_routes(cfg: &mut web::ServiceConfig) {
        cfg.route("/signup", web::get().to(signup_form))
          .route("/signup", web::post().to(signup_submit));
          //.route("/test-end", web::get().to(test_user_delete)
      }

      let state: web::Data<AppState> = web::Data::new(AppState::new().await.unwrap());

      let test_app =   App::new()
                .wrap(from_fn(cookies))
                .app_data(state.clone())
                .configure(test_routes);

      let test_server = test::init_service(test_app).await;

      let test_signup_form_req = test::TestRequest::get()
                                              .uri("/signup")
                                              .insert_header(ContentType::html())
                                              .insert_header((USER_AGENT, "ActixTestUA/1.0"))
                                              .insert_header((X_FORWARDED_FOR, "192.168.1.1")) 
                                              .to_request();

      let test_signup_form_res = test::call_service(&test_server, test_signup_form_req).await;

      assert_eq!(test_signup_form_res.status(), 200);


      let cookies = test_signup_form_res.headers().get_all("set-cookie");

      let mut test_cookies = SessionCookies {
        sid: Cookie::new("place", "holder"),
        csrf: "place_holder".to_string(),
      };


      let mut value_str: String;
      for cookie in cookies {
        value_str = cookie.to_str().unwrap().to_string();

        let mut cookie_name: Vec<char> = Vec::new();
        let mut cookie_value : Vec<char> = Vec::new();
        let mut is_name: bool = true;
        for c in value_str.chars() {
          if is_name {
            if c == '=' {
              is_name = false;
            } else {
              cookie_name.push(c);
            }
          } else {
            if c == ';' {
              break;
            } else {
              cookie_value.push(c);
            }
          }
        }

        let name = String::from_iter(&cookie_name);
        let value = String::from_iter(&cookie_value);

        if name == "sidarama" {
          test_cookies.sid = Cookie::new(name, value);
        } else if name == "seasurfarama" {
          test_cookies.csrf = value;
        }

      }

      let post_body = SignupBody {
        email: "brian@notearama.com".to_string(),
        password: "4N5yA9PuHTP4UW-6MU#ez7".to_string(),
      };


      let test_signup_req = test::TestRequest::post()
                                              .uri("/signup")
                                              .insert_header(ContentType::json())
                                              .insert_header((USER_AGENT, "ActixTestUA/1.0"))
                                              .insert_header((X_FORWARDED_FOR, "192.168.1.1"))
                                              .insert_header(("SEASURF", test_cookies.csrf))
                                              .cookie(test_cookies.sid.clone())
                                              .set_json(&Json(serde_json::json!(&post_body)))
                                              .to_request();

      let test_signup_res = test::call_service(&test_server, test_signup_req).await;

      let signup_status: u16 = test_signup_res.status().as_u16();

      assert_eq!(signup_status, 201);


      let remove_test_user = test::TestRequest::get()
                                              .uri("/test-end")
                                              .insert_header((USER_AGENT, "ActixTestUA/1.0"))
                                              .insert_header((X_FORWARDED_FOR, "192.168.1.1"))
                                              .cookie(test_cookies.sid.clone())
                                              .to_request();

      let test_remove_tester = test::call_service(&test_server, remove_test_user).await;
      
      assert_eq!(test_remove_tester.status(), 200);

      Ok(())
    }
}