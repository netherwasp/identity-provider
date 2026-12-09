import { CommonModule } from '@angular/common';
import { Component, effect, inject } from '@angular/core';
import {
  AbstractControlOptions,
  AbstractControl,
  ValidationErrors,
  ValidatorFn,
  FormGroup,
  FormBuilder,
  Validators,
  ReactiveFormsModule,
  FormsModule,
} from '@angular/forms';
import { Router } from '@angular/router';
import { ButtonModule } from '@openng/optimus-ui/button';
import { InputGroupModule } from '@openng/optimus-ui/inputgroup';
import { InputGroupAddonModule } from '@openng/optimus-ui/inputgroupaddon';
import { PasswordModule } from '@openng/optimus-ui/password';
import { IftaLabelModule } from '@openng/optimus-ui/iftalabel';
import { InputTextModule } from '@openng/optimus-ui/inputtext';
import { SelectModule } from '@openng/optimus-ui/select';
import { MessageModule } from '@openng/optimus-ui/message';
import { MatrixRain } from '../../animation/matrix-rain/matrix-rain';
import { COUNTRIES, Country } from '../../../interfaces/register-interface';
import {
  PASSWORD_MEDIUM_REGEX,
  PASSWORD_STRONG_REGEX,
  PasswordValidators,
} from '../../../utilties/validators';
import { registration_request } from '../../../../assets/wasm_package/api_wasm';
import { AuthRegistrationResponse, RequestResponse } from '../../../interfaces/http-msg-interface';
import { ApiState } from '../../../services/api-state';
import { MessageService } from '@openng/optimus-ui/api';
import { toToast } from '../../../utilties/dry-funct';
import { ToastModule } from '@openng/optimus-ui/toast';

export const fullNameValidator: ValidatorFn = (group: AbstractControl): ValidationErrors | null => {
  return !group.get('given_name')?.invalid &&
    group.get('given_name')?.value?.trim()?.length > 0 &&
    !group.get('family_name')?.invalid &&
    group.get('family_name')?.value?.trim()?.length > 0
    ? null
    : { fullNameInvalid: true };
};

@Component({
  selector: 'app-register',
  imports: [
    CommonModule,
    FormsModule,
    ReactiveFormsModule,
    ButtonModule,
    MatrixRain,
    MessageModule,
    PasswordModule,
    IftaLabelModule,
    InputTextModule,
    InputGroupModule,
    InputGroupAddonModule,
    SelectModule,
    ToastModule,
  ],
  standalone: true,
  templateUrl: './register.html',
  styleUrl: './register.scss',
  providers: [MessageService],
})
export class Register {
  private messageService = inject(MessageService);
  registerForm: FormGroup;
  countries: Country[] = COUNTRIES;
  strong_regex = PASSWORD_STRONG_REGEX;
  medium_regex = PASSWORD_MEDIUM_REGEX;

  async onLogIn() {
    this.router.navigate(['/']);
  }

  message_service = inject(MessageService);
  api_state = new ApiState<AuthRegistrationResponse>();
  constructor(
    private router: Router,
    private fb: FormBuilder,
  ) {
    this.registerForm = this.fb.group({
      username: ['', [Validators.required, Validators.minLength(6)]],
      email: ['', [Validators.required, Validators.email]],
      given_name: ['', [Validators.required, Validators.pattern(/^[a-zA-Z\s]+$/)]],
      family_name: ['', [Validators.required, Validators.pattern(/^[a-zA-Z\s]+$/)]],
      country_code: [null as Country | null, Validators.required],
      contact: ['', [Validators.required, Validators.pattern(/^[0-9]{6,15}$/)]],
      password: ['', [Validators.required, Validators.minLength(8), PasswordValidators.strength()]],
      confirm_password: ['', [Validators.required, PasswordValidators.match('password')]],
    });

    effect(() => {
      const res = this.api_state.last();
      if (!res) return;

      switch (res.body.type) {
        case 'registered':
          break;
        case 'error':
          this.message_service.add({
            severity: 'error',
            summary: 'Error',
            detail: res.body.message,
          });
          break;
        case 'event_message':
          this.messageService.add(toToast(res.body.message));
          break;
        default:
          break;
      }
    });
  }

  onPhoneInput(event: Event) {
    const input = event.target as HTMLInputElement;
    const digitsOnly = input.value.replace(/[^0-9]/g, ''); // strip anything that's not 0-9

    if (input.value !== digitsOnly) {
      input.value = digitsOnly;
      this.registerForm.get('contact')?.setValue(digitsOnly, { emitEvent: false });
    }
  }

  async onRegister() {
    if (this.registerForm.invalid) {
      this.registerForm.markAllAsTouched();
      return;
    }
    const { confirm_password, password, country_code, contact, ...rest } = this.registerForm.value;

    const national = String(contact).replace(/\s+/g, '').replace(/^0+/, '');
    const payload = {
      ...rest,
      password,
      contact: `${country_code.dial_code}${national}`, // standard OIDC claim name
    };

    // console.log('Registration payload', JSON.stringify(payload));
    let response: RequestResponse = await registration_request(JSON.stringify(payload));
  }
}
