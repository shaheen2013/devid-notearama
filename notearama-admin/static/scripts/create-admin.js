import { getCookie, submitNewAdmin, evalEmailSubmit } from "./forms.js";
import { validateAlphabeticNoSpace, validateAlphabeticWSpace, getStates, stripNonNumeric } from "./profile.js";


export function validatePhone(input) {
    // Check if length is greater than 15
    if (input.length > 15) {
        return false;
    }

    // Check if the string contains only numeric characters using regex
    // const regex = /^[0-9]+$/;
    const regex = /^\d{8,15}$/;

    return regex.test(input);
}

export function validateEmail(input) {
  const regex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
  return regex.test(input);
}



window.addEventListener("load", async () => {
  const statesByCountry = await getStates();



  const submitAdmin = document.getElementById("create-admin");

  // INPUTS
  const roleInput = document.getElementById("role");
  const emailInput = document.getElementById("email");
  const fnameInput = document.getElementById("first-name");
  const lnameInput = document.getElementById("last-name");
  const phoneInput = document.getElementById("phone");
  const mobileInput = document.getElementById("mobile");
  const countryInput = document.getElementById("country");
  const stateInput = document.getElementById("state");
  const cityInput = document.getElementById("city");

  // ERRORS
  const roleErr = document.getElementById("err-role");
  const emailErr = document.getElementById("err-email");
  const fnameErr = document.getElementById("err-fname");
  const lnameErr = document.getElementById("err-lname");
  const phoneErr = document.getElementById("err-phone");
  const mobileErr = document.getElementById("err-mobile");
  const countryErr = document.getElementById("err-country");
  const stateErr = document.getElementById("err-state");
  const cityErr = document.getElementById("err-city");

  if (roleInput) {
    roleInput.addEventListener("input", () => {
      roleErr.innerText = "";
    });
  }

  if (emailInput) {
    emailInput.addEventListener("input", () => {
      emailErr.innerText = "";
    });
  }

  if (fnameInput) {
    fnameInput.addEventListener("input", () => {
      fnameErr.innerText = "";
    });
  }

  if (lnameInput) {
    lnameInput.addEventListener("input", () => {
      lnameErr.innerText = "";
    });
  }

  if (phoneInput) {
    phoneInput.addEventListener("input", () => {
      phoneErr.innerText = "";
    });
  }

  if (mobileInput) {
    mobileInput.addEventListener("input", () => {
      mobileErr.innerText = "";
    });
  }

  if (countryInput) {
    countryInput.addEventListener("change", () => {
      countryInput.blur();
      countryErr.innerText = "";

      stateInput.innerHTML = "";
      statesByCountry[countryInput.value]["states"].forEach((state, idx) => {
        const newOption = document.createElement('option');

        if (idx === 0) {
          newOption.classList.add("c-666");
        }
        newOption.classList.add("profile");
        newOption.value = state;
        newOption.textContent = state;

        stateInput.appendChild(newOption);
      });

      stateInput.removeAttribute("disabled");
    });

    countryInput.addEventListener("focusout", () => {
      countryInput.blur();
    });
  }

  if (stateInput) {
    stateInput.addEventListener("change", () => {
      stateInput.blur();
      stateErr.innerText = "";
    });

    stateInput.addEventListener("input", () => {
      stateErr.innerText = "";
    });
  }

  if (cityInput) {
    cityInput.addEventListener("input", () => {
      cityErr.innerText = "";
    });
  }


  const manageInput = () => {
    let hasErrors = false;
    const errors = {};
    const body = {};

    // ROLE
    if (roleInput.value) {
      body.role = parseInt(roleInput.value, 10);
    } else {
      hasErrors = true;
      errors.role = "role is required.";
    }

    // EMIAL
    if (emailInput.value) {
      const isValidEmail = validateEmail(emailInput.value);
      if (isValidEmail) {
        body.email = emailInput.value;
      } else {
        hasErrors = true;
        errors.email = "given email is in an invalid format.";
      }
    } else {
      hasErrors = true;
      errors.email = "email is required.";
    }

    // FIRST NAME
    if (fnameInput.value) {
      if (fnameInput.value.length <= 64) {
        body.first_name = fnameInput.value;
      } else {
        hasErrors = true;
        errors.firstName = "first name must contain a maximum of 64 characters.";
      }
    } else {
      hasErrors = true;
      errors.firstName = "first name is required.";
    }

    // LAST NAME
    if (lnameInput.value) {
      if (lnameInput.value.length <= 64) {
        body.last_name = lnameInput.value;
      } else {
        hasErrors = true;
        errors.lastName = "last name must contain a maximum of 64 characters.";
      }
    } else {
      hasErrors = true;
      errors.lastName = "last name is required.";
    }

    // PHONE
    if (phoneInput.value) {
      const stripped = stripNonNumeric(phoneInput.value);
      if (validatePhone(stripped)) {
        body.phone = stripped;
      } else {
        hasErrors = true;
        errors.phone = "phone number must contain a number of digits between 8-15.";
      }
    }

    // MOBILE
    if (mobileInput.value) {
      const stripped = stripNonNumeric(mobileInput.value);
      console.log("STRIPPED: ", stripped);
      if (validatePhone(stripped)) {
        body.mobile = stripped;
      } else {
        hasErrors = true;
        errors.mobile = "mobile number must contain a number of digits between 8-15.";
      }
    } else {
      hasErrors = true;
      errors.mobile = "mobile number is required.";
    }

    // COUNTRY
    if (countryInput.value) {
      body.country = countryInput.value;
    } else {
      hasErrors = true;
      errors.country = "country is required.";
    }

    // STATE
    if (stateInput.value) {
      body.state = stateInput.value;
    } else {
      hasErrors = true;
      errors.state = "state is required.";
    }

    // CITY
    if (cityInput.value) {
      if (cityInput.value.length <= 96) {
        body.city = cityInput.value;
      } else {
        hasErrors = true;
        errors.city = "city must conttain a maximum of 96 characters.";
      }
    } else {
      hasErrors = true;
      errors.city = "city is required.";
    }

    if (hasErrors) {
      errors.isError = true;
      return errors;
    } else {
      return body;
    }
  }

  const setErrors = (errors) => {
    if (errors.role) {
      roleErr.innerText = errors.role;
    }
    if (errors.email) {
      emailErr.innerText = errors.email;
    }
    if (errors.firstName) {
      fnameErr.innerText = errors.firstName;
    }
    if (errors.lastName) {
      lnameErr.innerText = errors.lastName;
    }
    if (errors.phone) {
      phoneErr.innerText = errors.phone;
    }
    if (errors.mobile) {
      mobileErr.innerText = errors.mobile;
    }
    if (errors.country) {
      countryErr.innerText = errors.country;
    }
    if (errors.state) {
      stateErr.innerText = errors.state;
    }
    if (errors.city) {
      cityErr.innerText = errors.city;
    }
  }


  if (submitAdmin) {
    submitAdmin.addEventListener("click", async (e) => {
      e.preventDefault();
      console.log("SUBMITTED!!!");

      const output = manageInput();

      if (output.isError) {
        console.log("IS ERROR: ", output);
        setErrors(output);
      } else {
        const body = JSON.stringify(output);
        const res = await submitNewAdmin(body);
        // We only return on json error.
        setErrors(res);
      }
    });
  }
});