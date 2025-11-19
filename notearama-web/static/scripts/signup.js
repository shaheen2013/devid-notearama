import { validateEmail, evalEmailSubmit, submitNew } from '/static/scripts/forms2.js';

document.addEventListener("DOMContentLoaded", () => {
  // Elements

  // window.addEventListener("beforeunload", function() {
  //   document.cookie = "seasurfarama=; path=/; expires=Thu, 01 Jan 1970 00:00:00 GMT;";
  // });

  // Once everything is loaded, we hide the loading bar
  window.onload = () => {
      // Add email validation
      const email = document.getElementById("email");
      const emailErrs = document.getElementById("err-email");

      email.addEventListener("input", () =>  {
        emailErrs.innerText = validateEmail(email.value);
      });

      const passCont = document.getElementById("pass-cont");
      const password = document.getElementById("password");
      const mailIcon = document.getElementById("mail-ico");

      const form = document.getElementById("auth-form");
      // const filler = document.getElementById("auth-form-filler");

      const submit = document.getElementById("auth-submit");
      submit.addEventListener("click", (e) => {
        e.preventDefault();
        const computedStyle = window.getComputedStyle(submit);
        console.log("computed: ", computedStyle.bottom);
        const isValidEmail = evalEmailSubmit(email.value);

        if (computedStyle.bottom == '0px') {
          if (isValidEmail === true) {
            // Setup password strength checker
            const passwordRequirements = {
              capital: false,
              lowercase: false,
              number: false,
              specialChar: false,
              length: false
            };

            password.addEventListener('input', validatePassword);

            function validatePassword() {
              const passwordValue = password.value;
              
              // Check for capital letter
              passwordRequirements.capital = /[A-Z]/.test(passwordValue);
              updateRequirement('capital', passwordRequirements.capital);
              
              // Check for lowercase letter
              passwordRequirements.lowercase = /[a-z]/.test(passwordValue);
              updateRequirement('lowercase', passwordRequirements.lowercase);

              // Check for number
              passwordRequirements.number = /\d/.test(passwordValue);
              updateRequirement('number', passwordRequirements.number);

              // Check for special character
              passwordRequirements.specialChar = /[!@#$%^&*(),.?":{}|<>]/.test(passwordValue);
              updateRequirement('special-char', passwordRequirements.specialChar);

              // Check password length
              passwordRequirements.length = passwordValue.length >= 16;
              updateRequirement('length', passwordRequirements.length);

              // Enable submit button only if all conditions are met
              if (areAllRequirementsMet()) {
                submit.disabled = false;
                submit.innerText = "Sign Up";
              } else {
                submit.disabled = true;
                submit.innerText = "Provide a strong password";
              }
            }

            function updateRequirement(requirement, isValid) {
              const requirementElement = document.getElementById(requirement);
              if (isValid) {
                requirementElement.classList.add('valid');
              } else {
                requirementElement.classList.remove('valid');
              }
            }

            function areAllRequirementsMet() {
              return Object.values(passwordRequirements).every(Boolean);
            }





            passCont.classList.remove("none");
            emailErrs.innerText = "";
            password.setAttribute('tabindex', '0');
            submit.innerText = "Sign Up";
            submit.classList.add("send");
            mailIcon.classList.add("hidden");

            // SetInterval
            let counter = 0;
            const maxExecutions = 40;

            const intervalId = setInterval(() => {
              counter++; 

              // filler +5px every 100ms
              let currentHeight = 0;

              if (counter % 2 === 0) {
                currentHeight = parseInt(form.style.marginBottom || "0", 10);
                form.style.marginBottom = currentHeight - 1 + "px";
              } else {
                currentHeight = parseInt(form.style.marginBottom || "0", 10);
                form.style.marginBottom = currentHeight + 1 + "px";
              }
              
              if (counter >= maxExecutions) {
                submit.classList.add("trans-02");
                submit.disabled = true;
                submit.innerText = "Provide a strong password";
                clearInterval(intervalId);
              }
            }, 20); // 20ms

            const showPass = document.getElementById("show-pass");
            const showPassIcon = document.getElementById("pass-show-ico");
            const hidePassIcon = document.getElementById("pass-hide-ico");
            showPass.addEventListener("click", () => {
              if (password.type === "password") {
                password.type = "text";
                password.style.setProperty('font-size', '16px', 'important');
                showPassIcon.style.display = "none";
                hidePassIcon.style.display = "block";
              } else {
                password.type = "password";
                password.style.setProperty('font-size', '24px', 'important');
                hidePassIcon.style.display = "none";
                showPassIcon.style.display = "block";
              }
            });

          } else if (isValidEmail === false) {
            emailErrs.innerText = "please enter a valid email."
          } else {
            emailErrs.innerText = isValid; // 320 char limit exceeded.
          }
        } else {
          // Check value of isValid
          if (isValidEmail === true) {
            ;
          } else if (isValidEmail === false) {
            emailErrs.innerText = "please enter a valid email."
          } else {
            emailErrs.innerText = isValid; // 320 char limit exceeded.
          } 

          if (submit.disabled === false) {
            const body = JSON.stringify({
              email: email.value,
              password: password.value,
            });

            // Set Loading Spinner on submit button.
            submit.innerHTML = `<div id="submit-loader" class="submit-loader-black">
            <div class="submit-spinner"><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div></div>
          </div>`;
            submitNew(body);
            // Remove Loading Spinner
            submit.innerText = "Sign Up";
          }
        }
      });
  };
});

